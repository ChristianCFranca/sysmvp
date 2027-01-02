//! The model tree document: what each namespace declares, labelled for a reader.

use sysml_query::resolved_slice::{
    ElementKind, PublishedModel, SymbolToken, SyntaxPhrase, TextPosition, TreeContent, TreeElement,
    TreeStatements,
};

use crate::model_tree_wire::{
    ModelTreeNode, ModelTreePath, ModelTreePathParams, ModelTreeProject, ModelTreeRow,
    ModelTreeRowsResult,
};
use crate::trace::{digest, source};

/// The characters of a comment or expression a row has room for.
const MAX_LABEL: usize = 120;

/// The language-server request that answers [`crate::model_tree_wire::ModelTreeParams`].
pub const MODEL_TREE_METHOD: &str = "sysmvp/modelTree";
/// The language-server request that answers [`crate::model_tree_wire::ModelTreeRowsParams`].
pub const MODEL_TREE_ROWS_METHOD: &str = "sysmvp/modelTreeRows";
/// The language-server request that answers [`crate::model_tree_wire::ModelTreePathParams`].
pub const MODEL_TREE_PATH_METHOD: &str = "sysmvp/modelTreePath";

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

/// Where the tree of one project lists what is at a position of `document`.
pub fn model_tree_path(
    model: &PublishedModel,
    project_uri: String,
    document: &str,
    params: &ModelTreePathParams,
) -> Option<ModelTreePath> {
    let position = TextPosition {
        line: params.line,
        character: params.character,
    };
    let path = model
        .tree()
        .path(document, position, content(params.everything))?;
    Some(ModelTreePath {
        project_uri,
        is_library: path.is_library,
        rows: rows(model, &path.elements),
    })
}

fn content(everything: bool) -> TreeContent {
    if everything {
        TreeContent::Everything
    } else {
        TreeContent::Declarations
    }
}

fn rows(model: &PublishedModel, elements: &[TreeElement]) -> Vec<ModelTreeRow> {
    let mut statements = model.tree().statements();
    elements
        .iter()
        .filter_map(|element| row(model, element, &mut statements))
        .collect()
}

fn row(
    model: &PublishedModel,
    element: &TreeElement,
    statements: &mut TreeStatements<'_>,
) -> Option<ModelTreeRow> {
    // `satisfy r by p` has the effective name of `r`, and says more than that.
    let takes_name = element.is_named || element.kind != ElementKind::SatisfyRequirementUsage;
    let name = element.name.as_deref().filter(|_| takes_name);
    let (label, detail) = match name {
        Some(name) => (name.to_owned(), None),
        None => {
            let statement = statements.of(element);
            (
                shortened(&statement.label),
                statement.detail.as_ref().map(shortened),
            )
        }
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
        is_message: element.is_message,
        view: (element.kind == ElementKind::ViewUsage && element.is_named)
            .then(|| model.qualified_name(element.identity).map(str::to_owned))
            .flatten(),
        has_members: element.has_members,
        source: source(model, element.location),
    })
}

fn shortened(phrase: &SyntaxPhrase<'_>) -> String {
    cut(phrase.to_string(), MAX_LABEL)
}

fn cut(text: String, length: usize) -> String {
    match text.char_indices().nth(length) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn a_long_label_is_cut_between_characters() {
        assert_eq!(cut("éé éé".to_owned(), 3), "éé…");
        assert_eq!(cut("éé".to_owned(), 2), "éé");
    }
}
