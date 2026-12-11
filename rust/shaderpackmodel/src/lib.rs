// SPDX-FileCopyrightText: 2023 flowln <flowlnlnln@gmail.com>
//
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/ui/pages/modplatform/ShaderPackModel.h`
//! (`ResourceDownload::ShaderPackResourceModel`) using cxx-qt.
//!
//! The C++ class derives from `ResourceModel`, which itself derives from
//! `QAbstractListModel`. The whole `ResourceModel` hierarchy is out of scope
//! for this crate, so the QObject inherits `QAbstractListModel` directly and
//! keeps the subclass-specific surface: `searchWithTerm`, `debugName`,
//! `metaEntryBase` and the three `create*Arguments` helpers (kept as plain
//! Rust methods — they are only consumed by the model machinery, not by QML).
//!
//! Bridge layout follows the cxx-qt 0.10 `todo_app` example: includes and the
//! Qt base class go into `unsafe extern "C++"`, the QObject into
//! `unsafe extern "RustQt"`.

use std::pin::Pin;

use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QAbstractListModel >);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        /// Mirrors the base class's `Q_PROPERTY(QString search_term MEMBER
        /// m_search_term WRITE setSearchTerm)` — the property lives here
        /// because the C++ `ResourceModel` base is not bridged in this crate.
        #[qproperty(QString, search_term)]
        type ShaderPackResourceModel = super::ShaderPackResourceModelRust;

        /// The `searchWithTerm` public slot from the C++ header.
        #[qinvokable]
        #[cxx_name = "searchWithTerm"]
        fn search_with_term(self: Pin<&mut Self>, term: &QString, sort: u32);

        #[cxx_name = "debugName"]
        fn debug_name(&self) -> QString;

        /// Pure virtual in the C++ base, concrete here.
        #[cxx_name = "metaEntryBase"]
        fn meta_entry_base(&self) -> QString;
    }
}

/// Mirrors `ResourceAPI::SortingMethod` (ResourceAPI.h).
#[derive(Debug, Clone)]
pub struct SortingMethod {
    /// The index of the sorting method. Allows arbitrary ordering in the list of methods.
    pub index: i32,
    /// The real name of the sorting, as used in the respective API specification.
    pub internal_name: String,
    /// The human-readable name of the sorting, used for display in the UI.
    pub readable_name: String,
}

/// Mirrors `ResourceAPI::SearchArgs`.
#[derive(Debug, Default)]
pub struct SearchArgs {
    pub term: QString,
    pub sort: Option<SortingMethod>,
}

/// Mirrors `ResourceAPI::VersionSearchArgs`.
#[derive(Debug, Default)]
pub struct VersionSearchArgs {
    pub pack_id: String,
    pub versions_page: i32,
}

/// Mirrors `ResourceAPI::ProjectInfoArgs`.
#[derive(Debug, Default)]
pub struct ProjectInfoArgs {
    pub pack_id: String,
}

/// The Rust state behind the QObject. Default-constructible; the C++
/// constructor's `debugName` / `metaEntryBase` arguments are set through
/// [`ShaderPackResourceModelRust::configure`] instead of a `cxx_qt::Constructor`
/// impl, to keep this port self-contained.
#[derive(Default)]
pub struct ShaderPackResourceModelRust {
    search_term: QString,
    debug_name: String,
    meta_entry_base: String,
    sort: u32,
}

impl ShaderPackResourceModelRust {
    /// Stands in for `ShaderPackResourceModel(const BaseInstance&, ResourceAPI*,
    /// const QString& debugName, QString metaEntryBase)`.
    pub fn configure(&mut self, debug_name: String, meta_entry_base: String) {
        self.debug_name = debug_name;
        self.meta_entry_base = meta_entry_base;
    }

    /// Mirrors `createSearchArguments()`: term + chosen sorting.
    pub fn create_search_arguments(&self) -> SearchArgs {
        SearchArgs {
            term: self.search_term.clone(),
            sort: Some(SortingMethod {
                index: self.sort as i32,
                internal_name: String::new(),
                readable_name: String::new(),
            }),
        }
    }

    /// Mirrors `createVersionsArguments(const QModelIndex&)`.
    pub fn create_versions_arguments(&self, _index: &cxx_qt_lib::QModelIndex) -> VersionSearchArgs {
        VersionSearchArgs::default()
    }

    /// Mirrors `createInfoArguments(const QModelIndex&)`.
    pub fn create_info_arguments(&self, _index: &cxx_qt_lib::QModelIndex) -> ProjectInfoArgs {
        ProjectInfoArgs::default()
    }
}

use cxx_qt::CxxQtType;
use ffi::ShaderPackResourceModel;

impl ShaderPackResourceModel {
    /// Slot body: remember the term and the sorting index, the way the C++
    /// model feeds them into `createSearchArguments()`.
    pub fn search_with_term(mut self: Pin<&mut Self>, term: &QString, sort: u32) {
        self.as_mut().set_search_term(term.clone());
        self.rust_mut().sort = sort;
        // In the C++ port this triggers fetchMore()/a new search job; the
        // `ResourceModel` machinery is not bridged, so this port only keeps
        // the state update.
    }

    pub fn debug_name(&self) -> QString {
        self.rust().debug_name.clone().into()
    }

    pub fn meta_entry_base(&self) -> QString {
        self.rust().meta_entry_base.clone().into()
    }
}
