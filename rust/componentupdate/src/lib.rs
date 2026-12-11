// SPDX-License-Identifier: GPL-3.0-only

//! Port of the decision core of `launcher/minecraft/ComponentUpdateTask.cpp`
//! (817 lines — the dependency resolver the C++ file itself wants replaced by
//! a graph: "throw all this away and use a graph").
//!
//! Ported as pure functions over plain data:
//! - `LoadResult` composition and the `loadComponent` decision tree,
//! - `RequireEx` requirement composition (conflicting `equals` → error,
//!   `suggests` resolved with the [`ely_version`] ordering),
//! - trivial removals of dependency-only volatile components,
//! - `getTrivialComponentChanges` (Met/Missing/VersionNotSame/Locked),
//! - the hardcoded version-decision HACK (org.lwjgl → 2.9.1 etc.),
//! - `finalizeComponents` problem propagation,
//! - the `UpdateAction` state machine of `performUpdateActions`, with
//!   metadata lookups passed in as closures.
//!
//! The task orchestration (signals, remote load tasks, PackProfile writes)
//! stays in C++.

use ely_metaformat::Require;
use ely_version::Version;

// ---------------------------------------------------------------------------
// LoadResult
// ---------------------------------------------------------------------------

/// Mirrors `enum class LoadResult` — the discriminant order matters:
/// `composeLoadResult` takes the maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LoadResult {
    LoadedLocal,
    RequiresRemote,
    Failed,
}

/// Mirrors `LoadResult composeLoadResult(LoadResult a, LoadResult b)`.
pub fn compose_load_result(a: LoadResult, b: LoadResult) -> LoadResult {
    if a < b {
        b
    } else {
        a
    }
}

// ---------------------------------------------------------------------------
// Components (the view of `Component` the resolver needs)
// ---------------------------------------------------------------------------

/// Mirrors the `Component` fields the resolver reads and writes.
#[derive(Debug, Clone, Default)]
pub struct Component {
    pub uid: String,
    pub version: String,
    pub name: String,
    pub custom: bool,
    pub dependency_only: bool,
    pub cached_volatile: bool,
    pub cached_requires: Vec<Require>,
    pub cached_provides_recommendations: bool,
    /// whether a local (custom patch) file exists on disk
    pub has_local_file: bool,
    pub loaded: bool,
    /// set when a local patch file's uid differed and was rewritten
    pub file_changed: bool,
    pub problems: Vec<(ProblemSeverity, String)>,
    pub known_conflicts: Vec<String>,
    /// the pending update action, if any
    pub update_action: Option<UpdateAction>,
}

impl Component {
    pub fn add_problem(&mut self, severity: ProblemSeverity, message: String) {
        self.problems.push((severity, message));
    }

    /// Mirrors `Component::getProblemSeverity()` — Error dominates Warning.
    pub fn problem_severity(&self) -> Option<ProblemSeverity> {
        self.problems
            .iter()
            .map(|(s, _)| *s)
            .max_by_key(|s| match s {
                ProblemSeverity::Error => 1,
                ProblemSeverity::Warning => 0,
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemSeverity {
    Error,
    Warning,
}

// ---------------------------------------------------------------------------
// loadComponent
// ---------------------------------------------------------------------------

/// Mirrors `loadComponent(component, loadTask, netmode)` — without tasks.
///
/// `meta_version_loaded` mirrors `metaVersion->isLoaded()`; when it is false
/// the returned [`LoadResult::RequiresRemote`] (online) or
/// [`LoadResult::Failed`] (offline) mirrors the C++ task launching.
pub fn load_component(
    component: &mut Component,
    meta_version_loaded: bool,
    online: bool,
) -> LoadResult {
    if component.loaded {
        return LoadResult::LoadedLocal;
    }
    if component.has_local_file {
        // local patch file: uid fixup handled by the caller (file_changed)
        component.loaded = true;
        return LoadResult::LoadedLocal;
    }
    if meta_version_loaded {
        component.loaded = true;
        LoadResult::LoadedLocal
    } else if online {
        LoadResult::RequiresRemote
    } else {
        LoadResult::Failed
    }
}

// ---------------------------------------------------------------------------
// RequireEx composition
// ---------------------------------------------------------------------------

/// Mirrors `struct RequireEx : Meta::Require`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RequireEx {
    pub uid: String,
    pub equals_version: String,
    pub suggests: String,
    pub index_of_first_dependee: usize,
}

impl RequireEx {
    fn from_require(req: &Require, dependee: usize) -> Self {
        Self {
            uid: req.uid.clone(),
            equals_version: req.equals_version.clone(),
            suggests: req.suggests.clone(),
            index_of_first_dependee: dependee,
        }
    }
}

/// Mirrors `RequireCompositionResult composeRequirement(a, b)`.
pub fn compose_requirement(a: &RequireEx, b: &RequireEx) -> Result<RequireEx, ()> {
    debug_assert_eq!(a.uid, b.uid);
    let mut out = RequireEx {
        uid: a.uid.clone(),
        index_of_first_dependee: a.index_of_first_dependee.min(b.index_of_first_dependee),
        ..Default::default()
    };

    // equals: empty defers to the other; conflicting non-empty values fail
    if a.equals_version.is_empty() {
        out.equals_version = b.equals_version.clone();
    } else if b.equals_version.is_empty() {
        out.equals_version = a.equals_version.clone();
    } else if a.equals_version == b.equals_version {
        out.equals_version = a.equals_version.clone();
    } else {
        // FIXME (C++): mark error as explicit version conflict
        return Err(());
    }

    // suggests: empty defers to the other; otherwise the NEWER version wins
    if a.suggests.is_empty() {
        out.suggests = b.suggests.clone();
    } else if b.suggests.is_empty() {
        out.suggests = a.suggests.clone();
    } else {
        let a_ver = Version::new(&a.suggests);
        let b_ver = Version::new(&b.suggests);
        out.suggests = if a_ver < b_ver { b.suggests.clone() } else { a.suggests.clone() };
    }
    Ok(out)
}

/// Mirrors `gatherRequirementsFromComponents` — returns the composed set and
/// whether any conflicts occurred.
///
/// The C++ uses a `std::set<RequireEx>` ordered by uid; the port keeps a
/// Vec keyed by uid (insertion replaces in place, like set-erase+insert).
pub fn gather_requirements_from_components(components: &[Component]) -> (Vec<RequireEx>, bool) {
    let mut output: Vec<RequireEx> = Vec::new();
    let mut succeeded = true;
    for (component_num, component) in components.iter().enumerate() {
        for req in &component.cached_requires {
            let ex = RequireEx::from_require(req, component_num);
            if let Some(found) = output.iter().position(|r| r.uid == ex.uid) {
                match compose_requirement(&ex, &output[found]) {
                    Ok(merged) => output[found] = merged,
                    Err(()) => {
                        // "Conflicting requirements: uid versions: a ; b"
                        succeeded = false;
                    }
                }
            } else {
                output.push(ex);
            }
        }
    }
    (output, succeeded)
}

/// Mirrors `getTrivialRemovals` — uids of installed dependency-only volatile
/// components that nothing requires anymore.
pub fn get_trivial_removals(components: &[Component], reqs: &[RequireEx]) -> Vec<String> {
    components
        .iter()
        .filter(|c| c.dependency_only && c.cached_volatile)
        .filter(|c| !reqs.iter().any(|r| r.uid == c.uid))
        .map(|c| c.uid.clone())
        .collect()
}

/// The per-requirement decision (file-local `enum class Decision` in C++).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Decision {
    Undetermined,
    Met,
    Missing,
    VersionNotSame,
    LockedVersionNotSame,
}

/// Mirrors `getTrivialComponentChanges` — the per-requirement decision.
///
/// Returns `(to_add, to_change, succeeded)`.
pub fn get_trivial_component_changes(
    index: &[Component],
    input: &[RequireEx],
) -> (Vec<RequireEx>, Vec<RequireEx>, bool) {
    let mut to_add = Vec::new();
    let mut to_change = Vec::new();
    let mut succeeded = true;

    for req in input {
        let decision = if req.equals_version.is_empty() {
            // Req: uid
            if index.iter().any(|c| c.uid == req.uid) {
                Decision::Met
            } else {
                Decision::Missing
            }
        } else {
            // Req: uid == equalsVersion
            match index.iter().find(|c| c.uid == req.uid) {
                None => Decision::Missing,
                Some(comp) if comp.version != req.equals_version => {
                    if comp.custom {
                        Decision::LockedVersionNotSame
                    } else if comp.dependency_only {
                        Decision::VersionNotSame
                    } else {
                        Decision::LockedVersionNotSame
                    }
                }
                Some(_) => Decision::Met,
            }
        };
        report(decision, req, &mut to_add, &mut to_change, &mut succeeded);
    }
    (to_add, to_change, succeeded)
}

fn report(
    decision: Decision,
    req: &RequireEx,
    to_add: &mut Vec<RequireEx>,
    to_change: &mut Vec<RequireEx>,
    succeeded: &mut bool,
) {
    match decision {
        Decision::Undetermined => *succeeded = false, // "No decision for reqStr"
        Decision::Met => {}                           // "Is met."
        Decision::Missing => to_add.push(req.clone()), // "Is missing and should be added at N"
        Decision::VersionNotSame => to_change.push(req.clone()), // "can be changed"
        Decision::LockedVersionNotSame => *succeeded = false, // "cannot be changed"
    }
}

// ---------------------------------------------------------------------------
// The hardcoded version-decision HACK (C++ marked it FIXME four times)
// ---------------------------------------------------------------------------

/// Mirrors the placeholder logic deciding the version of a component being
/// added without an exact requirement:
/// - `org.lwjgl` → 2.9.1, `org.lwjgl3` → 3.1.2,
/// - `net.fabricmc.intermediary` / `org.quiltmc.hashed` → the net.minecraft
///   component's version,
/// - otherwise empty (undecided).
pub fn decide_version_for_add(add: &RequireEx, components: &[Component]) -> String {
    if !add.equals_version.is_empty() {
        return add.equals_version.clone();
    }
    if !add.suggests.is_empty() {
        return add.suggests.clone();
    }
    match add.uid.as_str() {
        "org.lwjgl" => "2.9.1".to_string(),
        "org.lwjgl3" => "3.1.2".to_string(),
        "net.fabricmc.intermediary" | "org.quiltmc.hashed" => components
            .iter()
            .find(|c| c.uid == "net.minecraft")
            .map(|c| c.version.clone())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

// ---------------------------------------------------------------------------
// finalizeComponents
// ---------------------------------------------------------------------------

/// Mirrors `ComponentUpdateTask::finalizeComponents()` — problem propagation
/// across the component index.
pub fn finalize_components(components: &mut [Component]) {
    let snapshot: Vec<Component> = components.to_vec();
    for component in components.iter_mut() {
        let requires = component.cached_requires.clone();
        for req in &requires {
            let Some(req_comp) = snapshot.iter().find(|c| c.uid == req.uid) else {
                component.add_problem(
                    ProblemSeverity::Error,
                    format!(
                        "{} is missing requirement {} {}",
                        component.name,
                        req.uid,
                        if req.equals_version.is_empty() { &req.suggests } else { &req.equals_version }
                    ),
                );
                continue;
            };
            if let Some(severity) = req_comp.problem_severity() {
                component.add_problem(
                    severity,
                    format!("{}, a dependency of this component, has reported issues", req_comp.name),
                );
            }
            if !req.equals_version.is_empty() && req.equals_version != req_comp.version {
                component.add_problem(
                    ProblemSeverity::Error,
                    format!(
                        "{}, a dependency of this component, is not the required version {}",
                        req_comp.name, req.equals_version
                    ),
                );
            } else if !req.suggests.is_empty() && req.suggests != req_comp.version {
                component.add_problem(
                    ProblemSeverity::Warning,
                    format!(
                        "{}, a dependency of this component, is not the suggested version {}",
                        req_comp.name, req.suggests
                    ),
                );
            }
        }
        let conflicts = component.known_conflicts.clone();
        for conflict in &conflicts {
            let Some(found) = snapshot.iter().find(|c| c.uid == *conflict) else {
                continue;
            };
            if found.custom {
                continue;
            }
            component.add_problem(
                ProblemSeverity::Warning,
                format!(
                    "{} and {} are known to not work together. It is recommended to remove one of them.",
                    component.name, found.name
                ),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// UpdateAction state machine (performUpdateActions)
// ---------------------------------------------------------------------------

/// Mirrors the `UpdateAction` std::variant.
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateAction {
    None,
    ChangeVersion { target_version: String },
    LatestRecommendedCompatible { parent_uid: String, parent_name: String, version: String },
    Remove,
    ImportantChanged { old_version: String },
}

/// Mirrors `collectTreeLinked(uid)` — components depending on `uid`, plus the
/// components `uid` itself depends on (transposed adjacency walk).
pub fn collect_tree_linked(uid: &str, components: &[Component]) -> Vec<usize> {
    let mut linked = Vec::new();
    for (idx, comp) in components.iter().enumerate() {
        if comp.cached_requires.iter().any(|r| r.uid == uid) {
            linked.push(idx);
        }
    }
    if let Some(comp) = components.iter().find(|c| c.uid == uid) {
        for dep in &comp.cached_requires {
            if let Some(found) = components.iter().position(|c| c.uid == dep.uid) {
                linked.push(found);
            }
        }
    }
    linked
}

/// One round of `performUpdateActions` over the component list.
///
/// * `recommended_or_latest(uid, parent_uid, parent_version)` mirrors the
///   metadata-index version-list lookup (`getRecommendedForParent` falling
///   back to `getLatestForParent`); `None` means no candidate.
/// * `required_set_of(uid, version)` mirrors
///   `metadataIndex()->getLoadedVersion(...)->requiredSet()`.
///
/// Returns the uids to remove this round (the C++ removes them immediately
/// after the visitor). Callers loop until `actions_added` is false, exactly
/// like the C++ do/while.
pub fn perform_update_actions_round(
    components: &mut [Component],
    recommended_or_latest: impl Fn(&str, &str, &str) -> Option<String>,
    required_set_of: impl Fn(&str, &str) -> Vec<Require>,
) -> (Vec<String>, bool) {
    let mut to_remove: Vec<String> = Vec::new();
    let mut added_actions = false;

    for idx in 0..components.len() {
        let Some(action) = components[idx].update_action.clone() else {
            continue;
        };
        match action {
            UpdateAction::None => {} // noop
            UpdateAction::ChangeVersion { target_version } => {
                components[idx].version = target_version;
            }
            UpdateAction::LatestRecommendedCompatible { parent_uid, parent_name, version } => {
                match recommended_or_latest(&components[idx].uid, &parent_uid, &version) {
                    Some(recommended) => components[idx].version = recommended,
                    None => components[idx].add_problem(
                        ProblemSeverity::Error,
                        format!(
                            "No compatible version of {} found for {} {}",
                            components[idx].name, parent_name, version
                        ),
                    ),
                }
            }
            UpdateAction::Remove => {
                to_remove.push(components[idx].uid.clone());
            }
            UpdateAction::ImportantChanged { old_version } => {
                let component_uid = components[idx].uid.clone();
                // for every requirement of the old version that is no longer
                // required, mark the old dependency for removal
                let still_required_uids: Vec<String> =
                    components[idx].cached_requires.iter().map(|r| r.uid.clone()).collect();
                for old_req in required_set_of(&component_uid, &old_version) {
                    if !still_required_uids.iter().any(|u| *u == old_req.uid) {
                        if let Some(old_req_comp) =
                            components.iter_mut().find(|c| c.uid == old_req.uid)
                        {
                            old_req_comp.update_action = Some(UpdateAction::Remove);
                            added_actions = true;
                        }
                    }
                }
                // update linked components to the new requirement version
                let linked = collect_tree_linked(&component_uid, components);
                let parent_requires: Vec<Require> = components[idx].cached_requires.clone();
                let (parent_id, parent_name, parent_version) = (
                    components[idx].uid.clone(),
                    components[idx].name.clone(),
                    components[idx].version.clone(),
                );
                for linked_idx in linked {
                    if linked_idx == idx {
                        continue;
                    }
                    if components[linked_idx].custom {
                        continue;
                    }
                    let comp_uid = components[linked_idx].uid.clone();
                    match parent_requires.iter().find(|r| r.uid == comp_uid) {
                        Some(parent_req) => {
                            let new_version = if parent_req.equals_version.is_empty() {
                                parent_req.suggests.clone()
                            } else {
                                parent_req.equals_version.clone()
                            };
                            if !new_version.is_empty() {
                                components[linked_idx].update_action =
                                    Some(UpdateAction::ChangeVersion { target_version: new_version });
                            } else {
                                components[linked_idx].update_action = Some(
                                    UpdateAction::LatestRecommendedCompatible {
                                        parent_uid: parent_id.clone(),
                                        parent_name: parent_name.clone(),
                                        version: parent_version.clone(),
                                    },
                                );
                            }
                        }
                        None => {
                            components[linked_idx].update_action =
                                Some(UpdateAction::LatestRecommendedCompatible {
                                    parent_uid: parent_id.clone(),
                                    parent_name: parent_name.clone(),
                                    version: parent_version.clone(),
                                });
                        }
                    }
                    added_actions = true;
                }
            }
        }
        components[idx].update_action = None; // clearUpdateAction()
    }
    (to_remove, added_actions)
}
