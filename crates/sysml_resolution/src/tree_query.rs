//! The published contract of the model tree: what each namespace declares, one level at a time.

use crate::{ElementKind, FeatureDirection, MembershipRole, SourceLocation, SymbolId, TextRange};

/// Which members a tree lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TreeContent {
    /// What a modeller names or relates.
    Declarations,
    /// Also what only supports it: imports, exposures, comments and documentation, successions,
    /// annotations and the `entry;` of a state.
    Everything,
}

/// Where a tree lists an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreePath {
    /// Whether the elements belong to a library and not to the workspace.
    pub is_library: bool,
    /// The element and what owns it, the outermost first. Never empty.
    pub elements: Box<[TreeElement]>,
}

/// One element of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeElement {
    pub identity: SymbolId,
    /// A redefinition that states no kind (`:>> mass = 2;`) has the kind of what it redefines.
    pub kind: ElementKind,
    /// The role the element plays in its owner.
    pub role: Option<MembershipRole>,
    /// Whether the author gave the element a name or a short name of its own. A `perform a` has
    /// the effective name of `a` and is not named.
    pub is_named: bool,
    /// The effective name.
    pub name: Option<Box<str>>,
    pub short_name: Option<Box<str>>,
    /// The definitions the author typed the element by.
    pub types: Box<[SymbolId]>,
    /// Whether the author typed a port by a conjugate (`~P`).
    pub is_conjugated: bool,
    /// Whether the author wrote `ref`.
    pub is_reference: bool,
    /// Whether the author declared a flow with `message`.
    pub is_message: bool,
    pub direction: Option<FeatureDirection>,
    /// The element's name, or its declaration when it has none.
    pub location: SourceLocation,
    /// The whole declaration, in the same document.
    pub declaration_range: TextRange,
    /// Whether the tree lists a member of this element.
    pub has_members: bool,
}
