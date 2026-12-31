//! The wire contract of the Columns window: what the columns of a table are and could be, and the
//! edit that writes the chosen ones. TypeScript bindings are generated from these declarations by
//! `cargo run -p views --bin view_bindings`.
//!
//! Every answer belongs to one model state, the `modelDigest` of the table on screen. Cells are in
//! the order of that table's rows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::wire::SourceRef;

pub const TABLE_COLUMNS_METHOD: &str = "spec42/tableColumns";
pub const TABLE_COLUMNS_EDIT_METHOD: &str = "spec42/tableColumnsEdit";

/// `spec42/tableColumns` parameters: the table, by the address every request about a view uses.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableColumnsParams {
    pub project_uri: String,
    pub model_digest: String,
    pub view_handle: String,
}

/// `spec42/tableColumns` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum TableColumnsResult {
    Ready {
        columns: TableColumnsDocument,
    },
    /// A file of the project does not parse, so no edit of it is safe.
    SyntaxError {
        at: SourceRef,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnsDocument {
    pub home: TableColumnsHome,
    /// The columns the model declares, in their order: that of the table's own.
    pub declared: Vec<DeclaredTableColumn>,
    /// The columns the elements in the rows could fill.
    pub options: Vec<TableColumnOption>,
}

/// Where the columns are declared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnsHome {
    /// The `rendering` that declares them; absent for the view's own `render`.
    pub rendering: Option<String>,
    pub source: SourceRef,
    /// The library that `rendering` belongs to, which no edit changes.
    pub library: Option<String>,
    /// What else uses `rendering`.
    pub shared_by: Vec<String>,
    /// Where a change can go, the usual place first.
    pub scopes: Vec<TableColumnsScope>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TableColumnsScope {
    /// The view's own `render`: no other view changes.
    View,
    /// The `rendering`, for every view that uses it.
    Rendering,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeclaredTableColumn {
    pub title: String,
    /// The option this column is, by `id`; absent for a column written in another way.
    pub option: Option<String>,
    /// What the column exposes that the model does not have, as written.
    pub not_found: Vec<String>,
    pub source: SourceRef,
    /// Whether the column has a name of its own to change.
    pub named: bool,
    /// Something else in the model refers to the column: where it is declared, it can be moved
    /// but neither renamed nor removed.
    pub referenced: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnOption {
    /// The same option in another state of the model has the same `id`.
    pub id: String,
    pub kind: TableColumnOptionKind,
    /// The name of the feature the column shows.
    pub feature: String,
    /// The element that declares the feature.
    pub of: Option<String>,
    pub cells: Vec<Option<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum TableColumnOptionKind {
    CaseSubject,
    CaseActors,
    CaseObjective,
    RequirementSubject,
    RequirementActors,
    RequirementStakeholders,
    RequirementConcerns,
    Documentation,
    Attribute,
    Metadata,
}

/// `spec42/tableColumnsEdit` parameters: every column the table is to have, in order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableColumnsEditParams {
    pub project_uri: String,
    pub model_digest: String,
    pub view_handle: String,
    pub scope: TableColumnsScope,
    pub columns: Vec<TableColumnChoice>,
    /// Write the edit in the editor; otherwise only answer with it.
    pub apply: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableColumnChoice {
    pub title: String,
    pub source: TableColumnSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "from", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TableColumnSource {
    /// A column the table has, by its place in `declared`.
    Declared { index: usize },
    /// A new column, by the `id` of its option.
    Option { id: String },
}

/// `spec42/tableColumnsEdit` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnsEditResult {
    /// The cells of the `Text` column the table has of its own beside the columns of the request.
    /// Absent when one of them takes its place, or when the rows have no text.
    pub text_cells: Option<Vec<Option<String>>>,
    pub edit: TableColumnsEdit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum TableColumnsEdit {
    /// Titles that cannot be used: nothing is written.
    Problems {
        problems: Vec<TableColumnProblem>,
    },
    Preview {
        text: TableColumnsText,
    },
    Applied {
        text: TableColumnsText,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnProblem {
    /// The column, by its place in the request.
    pub column: usize,
    pub message: String,
}

/// The declaration that changes, as whole lines, before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnsText {
    pub uri: String,
    /// The line of the document, zero based, that both texts start on.
    pub line: u32,
    pub before: String,
    pub after: String,
    /// The line of `after` that declares each column of the request.
    pub column_lines: Vec<u32>,
}
