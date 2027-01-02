//! The model tree wire contract. TypeScript bindings are generated from these declarations by
//! `cargo run -p views --bin view_bindings`.
//!
//! An answer is one level deep: a client asks for the elements its reader opens. An element token
//! identifies the same element in a later publication, as long as it is still declared.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::wire::SourceRef;

/// What a tree lists.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreeContent {
    /// Also list imports, comments, documentation, successions and annotations.
    pub everything: bool,
    /// List only these kinds and what owns them. Empty for every kind.
    pub kinds: Vec<ModelTreeKind>,
}

/// The kinds a reader tells apart, each with its definitions and usages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ModelTreeKind {
    Packages,
    Parts,
    Items,
    Attributes,
    Ports,
    Connections,
    Flows,
    Actions,
    States,
    Calculations,
    Requirements,
    UseCases,
    Cases,
    People,
    Views,
    Metadata,
}

/// `sysmvp/modelTree` parameters: the top of the tree of every open project.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreeParams {
    pub content: ModelTreeContent,
}

/// `sysmvp/modelTree` result. A folder without a model file of its own is left out.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeResult {
    pub projects: Vec<ModelTreeProject>,
    /// Why each project that is missing beside these could not be read.
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeProject {
    /// The root of the project, which names it in `sysmvp/modelTreeRows`.
    pub project_uri: String,
    /// Changes whenever the model does.
    pub model_digest: String,
    /// What the files of the project declare outside any other element.
    pub rows: Vec<ModelTreeRow>,
    /// Whether `sysmvp/modelTreeRows` has libraries to list for this project.
    pub has_libraries: bool,
    /// Every file of the project, whatever its kinds.
    pub files: Vec<ModelTreeFile>,
}

/// How the rows at the top of a tree share a file, those that a filter hides included.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeFile {
    pub uri: String,
    /// The line and character where each of them starts, in order.
    pub starts: Vec<[u32; 2]>,
}

/// `sysmvp/modelTreeRows` parameters: the next level below one node.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreeRowsParams {
    pub project_uri: String,
    pub below: ModelTreeNode,
    pub content: ModelTreeContent,
}

#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(tag = "node", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ModelTreeNode {
    Element {
        token: String,
    },
    /// The libraries the project uses, the standard library included.
    Libraries,
}

/// `sysmvp/modelTreeRows` result. Empty for an element that is no longer declared.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeRowsResult {
    pub model_digest: String,
    pub rows: Vec<ModelTreeRow>,
}

/// `sysmvp/modelTreePath` parameters: where the tree lists what is at a cursor.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreePathParams {
    pub model_uri: String,
    /// The project to prefer when `modelUri` is a library of several.
    #[serde(default)]
    #[ts(optional)]
    pub project_uri: Option<String>,
    /// Zero-based position in `modelUri`, in UTF-16 units.
    pub line: u32,
    pub character: u32,
    pub content: ModelTreeContent,
}

/// `sysmvp/modelTreePath` result.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreePathResult {
    /// `null` outside every declaration.
    pub path: Option<ModelTreePath>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreePath {
    pub project_uri: String,
    /// Whether the first row is below the libraries of the project.
    pub is_library: bool,
    /// The innermost element the tree lists and what owns it, the outermost first. Never empty.
    pub rows: Vec<ModelTreeRow>,
}

/// `sysmvp/modelTreeElement` parameters: what a reader asks about one element of a project.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreeElementParams {
    pub project_uri: String,
    pub token: String,
}

/// `sysmvp/modelTreeElement` result.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeElementResult {
    /// What the author wrote in the `doc` of the element, or in the element when it is a comment
    /// itself. `null` when there is none.
    pub documentation: Option<String>,
    /// The name that names exactly this element from anywhere in the model, as a reference or an
    /// import writes it. `null` when it has no name or shares it.
    pub qualified_name: Option<String>,
}

/// `sysmvp/modelTreeSearch` parameters: the elements of every open project that `query` describes.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelTreeSearchParams {
    /// Words in any order and letter case, with `::` or spaces between them. An element matches
    /// when its name, its kind or what owns it has each word, and its name or kind has one.
    pub query: String,
    pub content: ModelTreeContent,
}

/// `sysmvp/modelTreeSearch` result.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeSearchResult {
    /// The best matches first, each as the last row of its path.
    pub matches: Vec<ModelTreePath>,
    /// How many elements match, those left out of `matches` included.
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelTreeRow {
    pub token: String,
    /// The SysML or KerML metaclass, such as `PartDefinition`.
    pub kind: String,
    /// The role the element plays in its owner, such as `subject` or `actor`.
    pub role: Option<String>,
    /// The name, or what the author wrote when the element has none: the ends of a connection,
    /// the payload of a flow, the whole statement otherwise. Never empty.
    pub label: String,
    /// What the statement says beside its label: `a to b` of a flow, `by c` of a satisfy.
    pub detail: Option<String>,
    pub short_name: Option<String>,
    /// The definitions of a usage, with `~` before the type of a conjugated port.
    pub types: Vec<String>,
    /// Whether `source` is a name, and not a whole declaration.
    pub is_named: bool,
    /// Whether the author wrote `ref`.
    pub is_reference: bool,
    /// Whether the author declared a flow as a `message`.
    pub is_message: bool,
    /// What opens a view usage in the Views panel.
    pub view: Option<String>,
    pub has_members: bool,
    /// Whether the element is of none of the kinds asked for, and shows only where one is.
    pub is_context: bool,
    /// The name, or the declaration when the element has none.
    pub source: SourceRef,
    /// The whole declaration, in the same file and as `source` writes a range.
    pub extent: [u32; 4],
}
