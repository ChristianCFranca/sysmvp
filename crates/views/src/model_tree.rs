//! The model tree document: what each namespace declares, labelled for a reader.

mod statement;

use sysml_query::resolved_slice::{
    DocumentId, ElementKind, PublishedModel, SymbolToken, TreeContent, TreeElement,
};

use crate::model_tree_wire::{ModelTreeNode, ModelTreeProject, ModelTreeRow, ModelTreeRowsResult};
use crate::trace::{digest, source};
use statement::Statement;

/// The language-server request that answers [`crate::model_tree_wire::ModelTreeParams`].
pub const MODEL_TREE_METHOD: &str = "spec42/modelTree";
/// The language-server request that answers [`crate::model_tree_wire::ModelTreeRowsParams`].
pub const MODEL_TREE_ROWS_METHOD: &str = "spec42/modelTreeRows";

/// The top of the tree of one project.
pub fn model_tree(
    model: &PublishedModel,
    project_uri: String,
    everything: bool,
) -> ModelTreeProject {
    ModelTreeProject {
        project_uri,
        model_digest: digest(model),
        rows: rows(model, &model.tree().roots(false, content(everything))),
        has_libraries: model.tree().has_libraries(),
    }
}

/// The level below one node of the tree.
pub fn model_tree_rows(
    model: &PublishedModel,
    below: &ModelTreeNode,
    everything: bool,
) -> ModelTreeRowsResult {
    let content = content(everything);
    let elements = match below {
        ModelTreeNode::Libraries => model.tree().roots(true, content),
        ModelTreeNode::Element { token } => model
            .resolve_token(&SymbolToken::from_encoded(token.as_str()))
            .and_then(|symbol| model.tree().members(symbol, content))
            .unwrap_or_default(),
    };
    ModelTreeRowsResult {
        model_digest: digest(model),
        rows: rows(model, &elements),
    }
}

fn content(everything: bool) -> TreeContent {
    if everything {
        TreeContent::Everything
    } else {
        TreeContent::Declarations
    }
}

fn rows(model: &PublishedModel, elements: &[TreeElement]) -> Vec<ModelTreeRow> {
    let mut authored = Authored {
        model,
        reached: None,
    };
    elements
        .iter()
        .filter_map(|element| row(model, element, &mut authored))
        .collect()
}

fn row(
    model: &PublishedModel,
    element: &TreeElement,
    authored: &mut Authored<'_>,
) -> Option<ModelTreeRow> {
    // `satisfy r by p` has the effective name of `r`, and says more than that.
    let takes_name = element.is_named || element.kind != ElementKind::SatisfyRequirementUsage;
    let name = element.name.as_deref().filter(|_| takes_name);
    let Statement { label, detail } = match name {
        Some(name) => Statement {
            label: name.to_owned(),
            detail: None,
        },
        None => statement::read(
            element.kind,
            authored.declaration(element).unwrap_or_default(),
        ),
    };
    let conjugation = if element.is_conjugated { "~" } else { "" };
    Some(ModelTreeRow {
        token: model.symbol_token(element.identity)?.into_string(),
        kind: element.kind.as_str().to_owned(),
        role: element.role.map(|role| role.as_str().to_owned()),
        label,
        detail,
        short_name: element
            .short_name
            .as_deref()
            .filter(|_| takes_name)
            .map(str::to_owned),
        types: element
            .types
            .iter()
            .filter_map(|definition| {
                let trace = model.trace();
                let name = trace.spelling(*definition)?;
                Some(format!("{conjugation}{name}"))
            })
            .collect(),
        is_named: element.location.range != element.declaration_range,
        is_reference: element.is_reference,
        is_message: element.kind == ElementKind::FlowConnectionUsage
            && authored
                .declaration(element)
                .is_some_and(statement::is_message),
        view: (element.kind == ElementKind::ViewUsage && element.is_named)
            .then(|| model.qualified_name(element.identity).map(str::to_owned))
            .flatten(),
        has_members: element.has_members,
        source: source(model, element.location),
    })
}

/// Reads declarations from their sources. The members of an element follow each other, so a level
/// is read in one pass over its file.
struct Authored<'a> {
    model: &'a PublishedModel,
    /// The line reached in a document, and its offset.
    reached: Option<(DocumentId, u32, usize)>,
}

impl<'a> Authored<'a> {
    /// The text from the start of a declaration to the end of its file.
    fn declaration(&mut self, element: &TreeElement) -> Option<&'a str> {
        let document = element.location.document;
        let start = element.declaration_range.start;
        let text = self.model.source_text(document)?;
        let (mut line, mut offset) = match self.reached {
            Some((reached, line, offset)) if reached == document && line <= start.line => {
                (line, offset)
            }
            _ => (0, 0),
        };
        while line < start.line {
            offset += text[offset..].find('\n')? + 1;
            line += 1;
        }
        self.reached = Some((document, line, offset));
        let mut units = 0;
        let column = text[offset..].char_indices().find(|(_, character)| {
            let is_start = units >= start.character;
            units += character.len_utf16() as u32;
            is_start
        });
        Some(&text[offset + column?.0..])
    }
}
