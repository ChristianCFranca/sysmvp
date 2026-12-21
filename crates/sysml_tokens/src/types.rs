//! Token type constants for semantic highlighting (indices into the legend).

pub const TYPE_KEYWORD: u32 = 0;
pub const TYPE_STRING: u32 = 1;
pub const TYPE_NUMBER: u32 = 2;
pub const TYPE_COMMENT: u32 = 3;
pub const TYPE_OPERATOR: u32 = 4;
pub const TYPE_VARIABLE: u32 = 5;
pub const TYPE_TYPE: u32 = 6;
pub const TYPE_NAMESPACE: u32 = 7;
pub const TYPE_CLASS: u32 = 8;
pub const TYPE_INTERFACE: u32 = 9;
pub const TYPE_PROPERTY: u32 = 10;
pub const TYPE_FUNCTION: u32 = 11;
/// The comment text of a `doc` element: documentation is part of the model, not a comment.
pub const TYPE_DOC: u32 = 12;
/// The declared name of a definition.
pub const TYPE_DEFINITION: u32 = 13;
/// The declared name of a usage.
pub const TYPE_USAGE: u32 = 14;
/// A metadata definition or usage, `@M`, `#M`, or a metadata type an annotation applies.
pub const TYPE_METADATA: u32 = 15;
/// The declared name of a requirement or concern, definition or usage.
pub const TYPE_REQUIREMENT: u32 = 16;
/// A relationship keyword or operator: `:`, `:>`, `:>>`, `satisfy`, `verify`, `specializes`...
pub const TYPE_RELATIONSHIP: u32 = 17;
/// The declared name of an enumerated value.
pub const TYPE_ENUM_VALUE: u32 = 18;

pub const TYPE_NAMES: [&str; 19] = [
    "KEYWORD",
    "STRING",
    "NUMBER",
    "COMMENT",
    "OPERATOR",
    "VARIABLE",
    "TYPE",
    "NAMESPACE",
    "CLASS",
    "INTERFACE",
    "PROPERTY",
    "FUNCTION",
    "DOC",
    "DEFINITION",
    "USAGE",
    "METADATA",
    "REQUIREMENT",
    "RELATIONSHIP",
    "ENUM_VALUE",
];
