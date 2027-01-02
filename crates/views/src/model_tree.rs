//! The model tree document: what each namespace declares, labelled for a reader.

use sysml_query::resolved_slice::{
    ElementKind, PublishedModel, SymbolId, SymbolToken, SyntaxPhrase, TextPosition, TextRange,
    TreeContent, TreeElement, TreeKind, TreePath, TreeStatements,
};

use crate::model_tree_wire::{
    ModelTreeContent, ModelTreeElementResult, ModelTreeFile, ModelTreeKind, ModelTreeNode,
    ModelTreePath, ModelTreePathParams, ModelTreeProject, ModelTreeRow, ModelTreeRowsResult,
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
/// The language-server request that answers
/// [`crate::model_tree_wire::ModelTreeElementParams`].
pub const MODEL_TREE_ELEMENT_METHOD: &str = "sysmvp/modelTreeElement";

/// The top of the tree of one project.
pub fn model_tree(
    model: &PublishedModel,
    project_uri: String,
    shown: &ModelTreeContent,
) -> ModelTreeProject {
    ModelTreeProject {
        project_uri,
        model_digest: digest(model),
        rows: rows(model, &model.tree().roots(false, content(shown))),
        has_libraries: model.tree().has_libraries(),
        files: files(model, shown),
    }
}

fn files(model: &PublishedModel, shown: &ModelTreeContent) -> Vec<ModelTreeFile> {
    let tree = model.tree();
    // No filter by kind lists an import at the top, and then it is beside the rows.
    let support = shown.everything && shown.kinds.is_empty();
    let roots = tree.roots(
        false,
        TreeContent {
            support,
            ..TreeContent::default()
        },
    );
    tree.sources()
        .iter()
        .map(|document| ModelTreeFile {
            uri: model
                .document_identity(*document)
                .unwrap_or_default()
                .to_owned(),
            starts: roots
                .iter()
                .filter(|root| root.location.document == *document)
                .map(|root| root.declaration_range.start)
                .map(|start| [start.line, start.character])
                .collect(),
        })
        .collect()
}

/// The level below one node of the tree.
pub fn model_tree_rows(
    model: &PublishedModel,
    below: &ModelTreeNode,
    shown: &ModelTreeContent,
) -> ModelTreeRowsResult {
    let content = content(shown);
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
        .path(document, position, content(&params.content))?;
    Some(path_rows(model, project_uri, &path))
}

/// What a reader asks about the element that `token` names.
pub fn model_tree_element(model: &PublishedModel, token: &str) -> ModelTreeElementResult {
    let symbol = model.resolve_token(&SymbolToken::from_encoded(token));
    ModelTreeElementResult {
        documentation: symbol.and_then(|symbol| documentation(model, symbol)),
        qualified_name: symbol.and_then(|symbol| model.element_qualified_name(symbol)),
    }
}

/// What the author wrote about an element, or in it when it is a comment.
fn documentation(model: &PublishedModel, symbol: SymbolId) -> Option<String> {
    let texts: Vec<_> = model
        .tree()
        .documentation(symbol)
        .iter()
        // A list may start with an indented item.
        .map(|text| text.trim_end().trim_start_matches(['\r', '\n']))
        .filter(|text| !text.is_empty())
        .collect();
    (!texts.is_empty()).then(|| texts.join("\n\n"))
}

pub(crate) fn path_rows(
    model: &PublishedModel,
    project_uri: String,
    path: &TreePath,
) -> ModelTreePath {
    ModelTreePath {
        project_uri,
        is_library: path.is_library,
        rows: rows(model, &path.elements),
    }
}

pub(crate) fn content(shown: &ModelTreeContent) -> TreeContent {
    use ModelTreeKind as M;
    let kinds = shown.kinds.iter().map(|kind| match kind {
        M::Packages => TreeKind::Packages,
        M::Parts => TreeKind::Parts,
        M::Items => TreeKind::Items,
        M::Attributes => TreeKind::Attributes,
        M::Ports => TreeKind::Ports,
        M::Connections => TreeKind::Connections,
        M::Flows => TreeKind::Flows,
        M::Actions => TreeKind::Actions,
        M::States => TreeKind::States,
        M::Calculations => TreeKind::Calculations,
        M::Requirements => TreeKind::Requirements,
        M::UseCases => TreeKind::UseCases,
        M::Cases => TreeKind::Cases,
        M::People => TreeKind::People,
        M::Views => TreeKind::Views,
        M::Metadata => TreeKind::Metadata,
    });
    TreeContent {
        support: shown.everything,
        kinds: kinds.collect(),
    }
}

fn rows(model: &PublishedModel, elements: &[TreeElement]) -> Vec<ModelTreeRow> {
    let mut statements = model.tree().statements();
    elements
        .iter()
        .filter_map(|element| row(model, element, &mut statements))
        .collect()
}

/// The text of a row.
pub(crate) struct Reading {
    pub label: String,
    pub detail: Option<String>,
    pub short_name: Option<String>,
}

pub(crate) fn reading(element: &TreeElement, statements: &mut TreeStatements<'_>) -> Reading {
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
    Reading {
        label,
        detail,
        short_name: element
            .short_name
            .as_deref()
            .filter(|_| takes_name)
            .map(str::to_owned),
    }
}

fn row(
    model: &PublishedModel,
    element: &TreeElement,
    statements: &mut TreeStatements<'_>,
) -> Option<ModelTreeRow> {
    let Reading {
        label,
        detail,
        short_name,
    } = reading(element, statements);
    let conjugation = if element.is_conjugated { "~" } else { "" };
    Some(ModelTreeRow {
        token: model.symbol_token(element.identity)?.into_string(),
        kind: element.kind.as_str().to_owned(),
        role: element.role.map(|role| role.as_str().to_owned()),
        label,
        detail,
        short_name,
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
        is_context: element.is_context,
        source: source(model, element.location),
        extent: {
            let TextRange { start, end } = element.declaration_range;
            [start.line, start.character, end.line, end.character]
        },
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
