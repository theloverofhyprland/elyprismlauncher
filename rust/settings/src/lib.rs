// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/settings/Setting.cpp`, `SettingsObject.cpp`,
//! `INISettingsObject.cpp`, `OverrideSetting.cpp` and
//! `PassthroughSetting.cpp`.
//!
//! Key structural fact from the C++: `registerOverride`/`registerPassthrough`
//! refuse duplicate ids, so the wrapped (`other`) setting can never live in
//! the same object — it belongs to another SettingsObject (in practice the
//! global one) with its own storage. The port models that as
//! [`ForeignSetting`]: an owned `Setting` plus an optional shared map
//! standing in for the foreign INI.
//!
//! Qt's signal plumbing (SettingChanged -> changeSetting etc.) is folded
//! into direct calls. The macOS security-bookmark code (`Q_OS_MACOS`) and
//! the actual `INIFile::saveFile` disk write are the I/O seams: a suspended
//! save only latches a flag, matching `suspendSave`/`resumeSave`.
//!
//! `QVariant` is modeled by [`QVariant`]; `toBool` follows
//! `QString::toBool` semantics for string values.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Minimal `QVariant` stand-in.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum QVariant {
    #[default]
    Invalid,
    Bool(bool),
    Int(i64),
    Double(f64),
    Str(String),
    List(Vec<String>),
}

impl QVariant {
    /// Mirrors `QVariant::isValid()`.
    pub fn is_valid(&self) -> bool {
        !matches!(self, QVariant::Invalid)
    }
    /// Mirrors `QVariant::toBool()` (strings via `QString::toBool`).
    pub fn to_bool(&self) -> bool {
        match self {
            QVariant::Bool(b) => *b,
            QVariant::Int(i) => *i != 0,
            QVariant::Double(d) => *d != 0.0,
            QVariant::Str(s) => !(s.is_empty() || s == "0" || s.to_lowercase() == "false"),
            _ => false,
        }
    }
}

/// Mirrors `class Setting` (data fields; the signal emits become calls).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Setting {
    pub synonyms: Vec<String>,
    pub def_val: QVariant,
}

impl Setting {
    pub fn new(synonyms: Vec<String>, def_val: QVariant) -> Self {
        Self { synonyms, def_val }
    }
    /// Mirrors `QString Setting::id() const` — first synonym.
    pub fn id(&self) -> &str {
        &self.synonyms[0]
    }
    pub fn config_keys(&self) -> &[String] {
        &self.synonyms
    }
}

/// A setting owned by a *different* SettingsObject: its `get`/`set` route
/// through the foreign storage (`Setting::m_storage` in C++), or fall back
/// to the default value when there is none.
#[derive(Debug, Clone, Default)]
pub struct ForeignSetting {
    pub setting: Setting,
    pub storage: Option<Rc<RefCell<BTreeMap<String, QVariant>>>>,
}

impl ForeignSetting {
    pub fn new(synonyms: Vec<String>, def_val: QVariant) -> Self {
        Self { setting: Setting::new(synonyms, def_val), storage: None }
    }
    pub fn with_storage(synonyms: Vec<String>, def_val: QVariant, storage: Rc<RefCell<BTreeMap<String, QVariant>>>) -> Self {
        Self { setting: Setting::new(synonyms, def_val), storage: Some(storage) }
    }
    fn retrieve(&self) -> QVariant {
        if let Some(store) = &self.storage {
            for key in self.setting.config_keys() {
                if let Some(v) = store.borrow().get(key) {
                    return v.clone();
                }
            }
        }
        QVariant::Invalid
    }
    /// Mirrors `Setting::get()` on the foreign object.
    pub fn get(&self) -> QVariant {
        let test = self.retrieve();
        if !test.is_valid() {
            return self.setting.def_val.clone();
        }
        test
    }
    /// Mirrors `Setting::defValue()`.
    pub fn def_value(&self) -> QVariant {
        self.setting.def_val.clone()
    }
    /// Mirrors `Setting::set(value)` -> the foreign `changeSetting`.
    pub fn set(&self, value: QVariant) {
        if let Some(store) = &self.storage {
            let mut store = store.borrow_mut();
            let mut it = self.setting.config_keys().iter();
            let first = it.next().cloned();
            if let Some(first) = first {
                for k in it {
                    store.remove(k);
                }
                store.insert(first, value);
            }
        }
    }
    /// Mirrors `Setting::reset()` -> the foreign `resetSetting`.
    pub fn reset(&self) {
        if let Some(store) = &self.storage {
            let mut store = store.borrow_mut();
            for k in self.setting.config_keys() {
                store.remove(k);
            }
        }
    }
}

/// Which flavor of setting an entry is.
#[derive(Debug, Clone)]
pub enum Kind {
    Plain,
    /// `OverrideSetting(other, gate)` — gate required, always overriding
    /// when the gate reads true.
    Override { other: ForeignSetting, gate: String },
    /// `PassthroughSetting(other, gate)` — the gate may be absent.
    Passthrough { other: ForeignSetting, gate: Option<String> },
}

#[derive(Debug, Clone)]
pub struct SettingEntry {
    pub setting: Setting,
    pub kind: Kind,
}

/// The INI-backed storage contents; `loadFile`/`saveFile` are the I/O seam.
#[derive(Debug, Clone, Default)]
pub struct IniStore {
    pub entries: BTreeMap<String, QVariant>,
    pub file_path: String,
    pub suspend_save: bool,
    pub do_save: bool,
}

#[derive(Debug, Clone, Default)]
pub enum Storage {
    #[default]
    None,
    Ini(IniStore),
}

/// Mirrors `class SettingsObject` (+ `INISettingsObject` overrides).
#[derive(Debug, Clone, Default)]
pub struct SettingsObject {
    pub settings: Vec<SettingEntry>,
    pub storage: Storage,
}

impl SettingsObject {
    pub fn new_ini(file_path: &str, initial: BTreeMap<String, QVariant>) -> Self {
        Self {
            settings: Vec::new(),
            storage: Storage::Ini(IniStore {
                entries: initial,
                file_path: file_path.to_string(),
                suspend_save: false,
                do_save: false,
            }),
        }
    }

    fn ini(&mut self) -> &mut IniStore {
        match &mut self.storage {
            Storage::Ini(ini) => ini,
            Storage::None => panic!("no INI storage"),
        }
    }

    fn do_save(&mut self) {
        // INISettingsObject::doSave — the disk write is the seam; we only
        // track the suspend/resume latch.
        let ini = self.ini();
        if ini.suspend_save {
            ini.do_save = true;
        }
    }

    /// Mirrors `SettingsObject::registerSetting(synonyms, defVal)`.
    pub fn register_setting(&mut self, synonyms: Vec<String>, def_val: QVariant) -> Option<usize> {
        if synonyms.is_empty() {
            return None;
        }
        if self.contains(&synonyms[0]) {
            // qCritical: "Failed to register setting %1. ID already exists."
            return None;
        }
        self.settings.push(SettingEntry { setting: Setting::new(synonyms, def_val), kind: Kind::Plain });
        Some(self.settings.len() - 1)
    }

    /// Mirrors `SettingsObject::registerOverride(original, gate)` — the
    /// original lives in another object.
    pub fn register_override(&mut self, original: &ForeignSetting, gate: &str) -> Option<usize> {
        if self.contains(original.setting.id()) {
            return None;
        }
        if original.setting.def_val.is_valid() {
            // C++ passes QVariant() as the def value for wrappers
        }
        self.settings.push(SettingEntry {
            setting: Setting::new(original.setting.config_keys().to_vec(), QVariant::Invalid),
            kind: Kind::Override { other: original.clone(), gate: gate.to_string() },
        });
        Some(self.settings.len() - 1)
    }

    /// Mirrors `SettingsObject::registerPassthrough(original, gate)`.
    pub fn register_passthrough(&mut self, original: &ForeignSetting, gate: Option<&str>) -> Option<usize> {
        if self.contains(original.setting.id()) {
            return None;
        }
        self.settings.push(SettingEntry {
            setting: Setting::new(original.setting.config_keys().to_vec(), QVariant::Invalid),
            kind: Kind::Passthrough { other: original.clone(), gate: gate.map(str::to_string) },
        });
        Some(self.settings.len() - 1)
    }

    /// Mirrors `SettingsObject::getSetting(id)` — index or none.
    pub fn get_setting(&self, id: &str) -> Option<usize> {
        self.settings.iter().position(|e| e.setting.id() == id)
    }

    pub fn get_entry(&self, id: &str) -> Option<&SettingEntry> {
        self.get_setting(id).map(|i| &self.settings[i])
    }

    pub fn contains(&self, id: &str) -> bool {
        self.get_setting(id).is_some()
    }

    /// Mirrors `INISettingsObject::retrieveValue(setting)`: first existing
    /// config key wins.
    fn retrieve_value(&self, keys: &[String]) -> QVariant {
        if let Storage::Ini(ini) = &self.storage {
            for key in keys {
                if let Some(v) = ini.entries.get(key) {
                    return v.clone();
                }
            }
        }
        QVariant::Invalid
    }

    /// Mirrors `Setting::get()` for a plain setting (storage may be absent).
    fn plain_get(&self, setting: &Setting) -> QVariant {
        let test = self.retrieve_value(setting.config_keys());
        if !test.is_valid() {
            return setting.def_val.clone();
        }
        test
    }

    /// Resolve a setting's value through its kind — `Setting::get()` /
    /// `OverrideSetting::get()` / `PassthroughSetting::get()`.
    pub fn get(&self, id: &str) -> QVariant {
        let Some(idx) = self.get_setting(id) else {
            return QVariant::Invalid;
        };
        let entry = &self.settings[idx];
        match &entry.kind {
            Kind::Plain => self.plain_get(&entry.setting),
            Kind::Override { other, gate } => {
                let overriding = self.get(gate).to_bool();
                if overriding {
                    // Setting::get(); defValue() == other->get()
                    let test = self.retrieve_value(entry.setting.config_keys());
                    if !test.is_valid() {
                        other.get()
                    } else {
                        test
                    }
                } else {
                    other.get()
                }
            }
            Kind::Passthrough { other, gate } => {
                let overriding = gate.as_ref().map(|g| self.get(g).to_bool()).unwrap_or(false);
                if overriding {
                    let test = self.retrieve_value(entry.setting.config_keys());
                    if !test.is_valid() {
                        other.get() // defValue() == other->get() while overriding
                    } else {
                        test
                    }
                } else {
                    other.get()
                }
            }
        }
    }

    /// Mirrors `defValue()` through the kinds.
    pub fn def_value(&self, id: &str) -> QVariant {
        let Some(entry) = self.get_entry(id) else {
            return QVariant::Invalid;
        };
        match &entry.kind {
            Kind::Plain => entry.setting.def_val.clone(),
            Kind::Override { other, .. } => other.get(),
            Kind::Passthrough { other, gate } => {
                let overriding = gate.as_ref().map(|g| self.get(g).to_bool()).unwrap_or(false);
                if overriding {
                    other.get()
                } else {
                    other.def_value()
                }
            }
        }
    }

    /// Mirrors `INISettingsObject::changeSetting(setting, value)`.
    fn change_setting(&mut self, keys: &[String], value: QVariant) {
        let id = keys[0].clone();
        if !self.contains(&id) {
            return;
        }
        if value.is_valid() {
            let mut it = keys.iter();
            let first = it.next().unwrap().clone();
            for k in it {
                self.ini().entries.remove(k);
            }
            self.ini().entries.insert(first, value);
        } else {
            for k in keys {
                self.ini().entries.remove(k);
            }
        }
        self.do_save();
    }

    /// Mirrors `INISettingsObject::resetSetting(setting)`.
    fn reset_setting(&mut self, keys: &[String]) {
        let id = keys[0].clone();
        if !self.contains(&id) {
            return;
        }
        for k in keys {
            self.ini().entries.remove(k);
        }
        self.do_save();
    }

    /// Mirrors `SettingsObject::set(id, value)` -> `Setting::set(value)` ->
    /// `changeSetting`, plus the Override/Passthrough delegation.
    pub fn set(&mut self, id: &str, value: QVariant) -> bool {
        let Some(idx) = self.get_setting(id) else {
            // qCritical: "Error changing setting %1. Setting doesn't exist."
            return false;
        };
        let keys: Vec<String> = self.settings[idx].setting.config_keys().to_vec();
        match self.settings[idx].kind.clone() {
            Kind::Plain => self.change_setting(&keys, value),
            Kind::Override { .. } => self.change_setting(&keys, value),
            Kind::Passthrough { other, gate } => {
                let overriding = gate.as_ref().map(|g| self.get(g).to_bool()).unwrap_or(false);
                if overriding {
                    self.change_setting(&keys, value.clone());
                }
                // always: m_other->set(value)
                other.set(value);
            }
        }
        true
    }

    /// Mirrors `SettingsObject::reset(id)` -> `Setting::reset()` (and the
    /// Passthrough delegation to `m_other->reset()`).
    pub fn reset(&mut self, id: &str) {
        let Some(idx) = self.get_setting(id) else { return };
        let keys: Vec<String> = self.settings[idx].setting.config_keys().to_vec();
        match self.settings[idx].kind.clone() {
            Kind::Plain | Kind::Override { .. } => self.reset_setting(&keys),
            Kind::Passthrough { other, gate } => {
                let overriding = gate.as_ref().map(|g| self.get(g).to_bool()).unwrap_or(false);
                if overriding {
                    self.reset_setting(&keys);
                }
                // always: m_other->reset()
                other.reset();
            }
        }
    }

    /// Mirrors `SettingsObject::reload()` — re-write every current value.
    pub fn reload(&mut self) -> bool {
        for i in 0..self.settings.len() {
            let id = self.settings[i].setting.id().to_string();
            let value = self.get(&id);
            let keys = self.settings[i].setting.config_keys().to_vec();
            self.change_setting(&keys, value);
        }
        true
    }

    /// Mirrors `INISettingsObject::suspendSave` / `resumeSave`.
    pub fn suspend_save(&mut self) {
        self.ini().suspend_save = true;
    }
    pub fn resume_save(&mut self) {
        let ini = self.ini();
        ini.suspend_save = false;
        // if (m_doSave) m_ini.saveFile(m_filePath);
        ini.do_save = false;
    }

    /// Mirrors `SettingsObject::getOrRegisterSetting(id, defVal)`.
    pub fn get_or_register_setting(&mut self, id: &str, def_val: QVariant) -> Option<usize> {
        if self.contains(id) {
            self.get_setting(id)
        } else {
            self.register_setting(vec![id.to_string()], def_val)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj() -> SettingsObject {
        SettingsObject::new_ini("instance.cfg", BTreeMap::new())
    }

    #[test]
    fn register_get_set_roundtrip() {
        let mut o = obj();
        assert!(o.register_setting(vec!["IntroState".into()], QVariant::Bool(true)).is_some());
        // missing -> default
        assert_eq!(o.get("IntroState"), QVariant::Bool(true));
        // set writes the ini under the first key
        assert!(o.set("IntroState", QVariant::Bool(false)));
        assert_eq!(o.get("IntroState"), QVariant::Bool(false));
        // unknown id fails
        assert!(!o.set("nope", QVariant::Bool(true)));
    }

    #[test]
    fn duplicate_registration_fails() {
        let mut o = obj();
        o.register_setting(vec!["a".into()], QVariant::Invalid);
        assert!(o.register_setting(vec!["a".into()], QVariant::Invalid).is_none());
        assert!(o.register_setting(vec![], QVariant::Invalid).is_none());
    }

    #[test]
    fn synonyms_first_key_wins_others_removed() {
        let mut o = obj();
        o.register_setting(vec!["key".into(), "oldKey".into()], QVariant::Int(0));
        o.ini().entries.insert("oldKey".into(), QVariant::Int(42));
        // retrieve: first existing key in config order
        assert_eq!(o.get("key"), QVariant::Int(42));
        o.set("key", QVariant::Int(7));
        assert_eq!(o.ini().entries.get("oldKey"), None); // removed
        assert_eq!(o.ini().entries.get("key"), Some(&QVariant::Int(7)));
    }

    #[test]
    fn reset_removes_keys() {
        let mut o = obj();
        o.register_setting(vec!["k".into()], QVariant::Int(5));
        o.set("k", QVariant::Int(9));
        o.reset("k");
        assert_eq!(o.get("k"), QVariant::Int(5)); // falls back to default
    }

    /// The "global" object's map, as the other end of a ForeignSetting.
    fn global_store() -> Rc<RefCell<BTreeMap<String, QVariant>>> {
        Rc::new(RefCell::new(BTreeMap::new()))
    }

    #[test]
    fn override_setting_gates_the_write() {
        let store = global_store();
        let base = ForeignSetting::with_storage(
            vec!["base".into()],
            QVariant::Str("def".into()),
            store.clone(),
        );
        let mut o = obj();
        o.register_setting(vec!["gate".into()], QVariant::Bool(false));
        o.register_override(&base, "gate").unwrap();

        // not overriding -> other's value
        assert_eq!(o.get("base"), QVariant::Str("def".into()));
        // overriding -> storage value / other's get as default
        o.set("gate", QVariant::Bool(true));
        o.set("base", QVariant::Str("over".into()));
        assert_eq!(o.get("base"), QVariant::Str("over".into()));
        o.reset("base");
        assert_eq!(o.get("base"), QVariant::Str("def".into()));
        // defValue of the override is other->get()
        assert_eq!(o.def_value("base"), QVariant::Str("def".into()));
    }

    #[test]
    fn passthrough_writes_both_layers() {
        let store = global_store();
        let base = ForeignSetting::with_storage(
            vec!["base".into()],
            QVariant::Str("def".into()),
            store.clone(),
        );
        let mut o = obj();
        o.register_setting(vec!["gate".into()], QVariant::Bool(false));
        o.register_passthrough(&base, Some("gate")).unwrap();

        // gate off: set only writes m_other (the global map)
        o.set("base", QVariant::Str("v1".into()));
        assert_eq!(store.borrow().get("base"), Some(&QVariant::Str("v1".into())));
        assert_eq!(o.get("base"), QVariant::Str("v1".into()));

        // gate on: writes its own layer then always m_other
        o.set("gate", QVariant::Bool(true));
        o.set("base", QVariant::Str("v2".into()));
        assert_eq!(o.get("base"), QVariant::Str("v2".into()));
        assert_eq!(store.borrow().get("base"), Some(&QVariant::Str("v2".into())));

        // reset: clears when overriding and always resets other
        o.reset("base");
        assert_eq!(o.get("base"), QVariant::Str("def".into()));
        assert!(!store.borrow().contains_key("base"));
    }

    #[test]
    fn passthrough_def_value_depends_on_gate() {
        let base = ForeignSetting::new(vec!["base".into()], QVariant::Str("def".into()));
        let mut o = obj();
        o.register_setting(vec!["gate".into()], QVariant::Bool(false));
        o.register_passthrough(&base, Some("gate")).unwrap();
        // gate off: defValue() == other->defValue()
        assert_eq!(o.def_value("base"), QVariant::Str("def".into()));
    }

    #[test]
    fn passthrough_without_gate() {
        let store = global_store();
        let base = ForeignSetting::with_storage(
            vec!["base".into()],
            QVariant::Str("def".into()),
            store.clone(),
        );
        let mut o = obj();
        o.register_passthrough(&base, None).unwrap();
        // isOverriding() == false without a gate
        assert_eq!(o.get("base"), QVariant::Str("def".into()));
        o.set("base", QVariant::Str("v".into()));
        assert_eq!(o.get("base"), QVariant::Str("v".into()));
        assert_eq!(store.borrow().get("base"), Some(&QVariant::Str("v".into())));
    }

    #[test]
    fn suspend_resume_save_latch() {
        let mut o = obj();
        o.register_setting(vec!["k".into()], QVariant::Int(1));
        o.suspend_save();
        o.set("k", QVariant::Int(2));
        o.resume_save(); // the latched save fires (seam: no disk write here)
        assert_eq!(o.get("k"), QVariant::Int(2));
    }

    #[test]
    fn reload_rewrites_values() {
        let mut o = obj();
        o.register_setting(vec!["k".into()], QVariant::Int(3));
        o.set("k", QVariant::Int(4));
        assert!(o.reload());
        assert_eq!(o.get("k"), QVariant::Int(4));
    }

    #[test]
    fn get_or_register() {
        let mut o = obj();
        assert!(o.get_or_register_setting("x", QVariant::Int(1)).is_some());
        assert!(o.get_or_register_setting("x", QVariant::Int(2)).is_some());
        assert_eq!(o.get("x"), QVariant::Int(1)); // not overwritten
    }

    #[test]
    fn to_bool_string_semantics() {
        assert!(QVariant::Str("true".into()).to_bool());
        assert!(QVariant::Str("1".into()).to_bool());
        assert!(!QVariant::Str("".into()).to_bool());
        assert!(!QVariant::Str("0".into()).to_bool());
        assert!(!QVariant::Str("False".into()).to_bool());
        assert!(QVariant::Str("yes".into()).to_bool()); // anything else
        assert!(!QVariant::Invalid.to_bool());
    }
}
