//! `spec42/tableColumns` and `spec42/tableColumnsEdit`: the columns of a table, for a person to
//! choose, and the edit that writes the choice in the model.

use language_service::table_columns::{ColumnChoice, ColumnsScope};
use sysml_query::resolved_slice::{
    ChosenTableColumn, EditRefusal, PublishedModel, SourceLocation, SymbolId, TableColumnKind,
    TableColumns, TableColumnsPlan,
};
use tower_lsp::jsonrpc::{Error, Result};
use tower_lsp::lsp_types::Url;
use views::table_columns_wire::{
    DeclaredTableColumn, TableColumnOption, TableColumnOptionKind, TableColumnProblem,
    TableColumnSource, TableColumnsDocument, TableColumnsEdit, TableColumnsEditParams,
    TableColumnsEditResult, TableColumnsHome, TableColumnsParams, TableColumnsResult,
    TableColumnsScope, TableColumnsText,
};
use views::wire::SourceRef;

use super::model_editing::{edit_error, refusal, undeclared_view, ViewAddress, ViewContext};
use super::Backend;
use crate::session::snapshot::ServerStateSnapshot;

/// The columns of one table and where they are declared.
struct Table {
    view: SymbolId,
    rows: Vec<SymbolId>,
    columns: TableColumns,
    plan: std::result::Result<TableColumnsPlan, EditRefusal>,
}

impl Table {
    fn of(context: &ViewContext) -> Result<Self> {
        let view = context.view.ok_or_else(undeclared_view)?;
        let rows = context
            .rows
            .as_deref()
            .ok_or_else(|| {
                refusal(
                    "unresolved",
                    "The selected view is not a table of elements.",
                )
            })?
            .iter()
            .map(|row| row.element)
            .collect::<Vec<_>>();
        let edits = context.publication.edits();
        let columns = edits.table_columns(view, &rows);
        let declared = columns
            .declared
            .iter()
            .map(|column| column.view)
            .collect::<Vec<_>>();
        let plan = edits.plan_table_columns(view, &declared);
        Ok(Self {
            view,
            rows,
            columns,
            plan,
        })
    }

    /// The options a column can be written for, by the name that identifies each.
    fn options<'a>(&'a self, model: &'a PublishedModel) -> Vec<(&'a str, usize)> {
        let mut seen = std::collections::BTreeSet::new();
        self.columns
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| {
                model
                    .edits()
                    .table_column_path(self.view, option.feature)
                    .is_some()
            })
            .filter_map(|(index, option)| Some((model.qualified_name(option.feature)?, index)))
            .filter(|(id, _)| seen.insert(*id))
            .collect()
    }
}

impl Backend {
    pub(super) async fn spec42_table_columns(
        &self,
        params: TableColumnsParams,
    ) -> Result<TableColumnsResult> {
        let address = address(&params.project_uri, params.model_digest, params.view_handle)?;
        let (state, context) = self.view_context(&address).await?;
        blocking(move || {
            let table = Table::of(&context)?;
            let snapshot = ServerStateSnapshot::new(&state, false);
            let plan = match &table.plan {
                Ok(plan) => plan,
                Err(EditRefusal::Incomplete) => {
                    let (uri, range) = language_service::table_columns::syntax_error(
                        &snapshot,
                        &address.project_uri,
                    )
                    .ok_or_else(|| {
                        refusal(
                            "incomplete",
                            "The model has errors that hide part of it. Fix them first.",
                        )
                    })?;
                    return Ok(TableColumnsResult::SyntaxError {
                        at: SourceRef {
                            uri: uri.into(),
                            range: [
                                range.start_line,
                                range.start_character,
                                range.end_line,
                                range.end_character,
                            ],
                        },
                    });
                }
                Err(refused) => return Err(plan_error(refused)),
            };
            Ok(TableColumnsResult::Ready {
                columns: document(&context.publication, &snapshot, &table, plan)?,
            })
        })
        .await
    }

    pub(super) async fn spec42_table_columns_edit(
        &self,
        params: TableColumnsEditParams,
    ) -> Result<TableColumnsEditResult> {
        let address = address(&params.project_uri, params.model_digest, params.view_handle)?;
        let (state, context) = self.view_context(&address).await?;
        let planning = std::sync::Arc::clone(&state);
        let (text_cells, edit) = blocking(move || {
            let table = Table::of(&context)?;
            let plan = table.plan.as_ref().map_err(plan_error)?;
            let model = &context.publication;
            let options = table.options(model);
            let choice = params
                .columns
                .into_iter()
                .map(|column| {
                    let source = match column.source {
                        TableColumnSource::Declared { index } => ChosenTableColumn::Declared(
                            table
                                .columns
                                .declared
                                .get(index)
                                .ok_or_else(Error::content_modified)?
                                .view,
                        ),
                        TableColumnSource::Option { id } => {
                            let (_, index) = options
                                .iter()
                                .find(|(option, _)| *option == id)
                                .ok_or_else(|| {
                                    refusal(
                                        "unresolved",
                                        format!("The rows of the table have no `{id}` to show."),
                                    )
                                })?;
                            ChosenTableColumn::Exposing(table.columns.options[*index].feature)
                        }
                    };
                    Ok(ColumnChoice {
                        source,
                        title: column.title,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let mut fixed = vec!["ID", "Name"];
            let chosen = choice
                .iter()
                .map(|column| column.source)
                .collect::<Vec<_>>();
            let text_cells = model.edits().automatic_text_column(&table.rows, &chosen);
            if text_cells.is_some() {
                fixed.push("Text");
            }
            let text_cells = text_cells.as_deref().map(cells);
            let problems =
                language_service::table_columns::title_problems(model, plan, &choice, &fixed);
            if !problems.is_empty() {
                return Ok((text_cells, Err(problems)));
            }
            let scope = match params.scope {
                TableColumnsScope::View => ColumnsScope::View,
                TableColumnsScope::Rendering => ColumnsScope::Rendering,
            };
            let snapshot = ServerStateSnapshot::new(&planning, false);
            language_service::table_columns::columns_edit(&snapshot, plan, &choice, scope)
                .map(|edit| (text_cells, Ok(edit)))
                .map_err(edit_error)
        })
        .await?;
        let edit = match edit {
            Ok(edit) => edit,
            Err(problems) => {
                let problems = problems
                    .into_iter()
                    .map(|problem| TableColumnProblem {
                        column: problem.column,
                        message: problem.message,
                    })
                    .collect();
                return Ok(TableColumnsEditResult {
                    text_cells,
                    edit: TableColumnsEdit::Problems { problems },
                });
            }
        };
        let text = TableColumnsText {
            uri: edit.document.into(),
            line: edit.line,
            before: edit.before,
            after: edit.after,
            column_lines: edit.column_lines,
        };
        if !params.apply {
            return Ok(TableColumnsEditResult {
                text_cells,
                edit: TableColumnsEdit::Preview { text },
            });
        }
        if !edit.edits.is_empty() {
            self.apply_edits(&state, edit.edits).await?;
        }
        Ok(TableColumnsEditResult {
            text_cells,
            edit: TableColumnsEdit::Applied { text },
        })
    }
}

fn cells(cells: &[Option<Box<str>>]) -> Vec<Option<String>> {
    cells
        .iter()
        .map(|cell| cell.as_deref().map(str::to_owned))
        .collect()
}

fn document(
    model: &PublishedModel,
    snapshot: &ServerStateSnapshot<'_>,
    table: &Table,
    plan: &TableColumnsPlan,
) -> Result<TableColumnsDocument> {
    let source = |location: SourceLocation| {
        let identity = model
            .document_identity(location.document)
            .ok_or_else(Error::content_modified)?;
        let uri = language_service::WorkspaceSnapshot::resolve_uri_for_path(snapshot, identity)
            .map_or_else(|| identity.to_owned(), Into::into);
        let (start, end) = (location.range.start, location.range.end);
        Ok::<_, Error>(SourceRef {
            uri,
            range: [start.line, start.character, end.line, end.character],
        })
    };
    let label = |symbol: SymbolId| {
        model
            .symbol_name(symbol)
            .or_else(|| model.qualified_name(symbol))
            .unwrap_or_default()
            .to_owned()
    };
    let options = table.options(model);
    let titles = model.edits().table_column_titles(table.view);
    let rendering = plan.rendering.as_ref();
    Ok(TableColumnsDocument {
        home: TableColumnsHome {
            rendering: rendering.map(|rendering| label(rendering.symbol)),
            source: source(
                rendering
                    .map(|rendering| rendering.declaration)
                    .or(plan.render_declaration)
                    .unwrap_or(plan.view),
            )?,
            library: rendering.and_then(|rendering| rendering.library).map(label),
            shared_by: rendering
                .iter()
                .flat_map(|rendering| rendering.shared_by.iter())
                .map(|user| label(*user))
                .collect(),
            scopes: language_service::table_columns::scopes(plan)
                .iter()
                .map(|scope| match scope {
                    ColumnsScope::View => TableColumnsScope::View,
                    ColumnsScope::Rendering => TableColumnsScope::Rendering,
                })
                .collect(),
        },
        declared: table
            .columns
            .declared
            .iter()
            .zip(&plan.columns)
            .zip(titles)
            .map(|((column, declaration), title)| {
                Ok(DeclaredTableColumn {
                    title: title.into(),
                    option: column
                        .option
                        .and_then(|index| options.iter().find(|(_, option)| *option == index))
                        .map(|(id, _)| (*id).to_owned()),
                    not_found: column.not_found.iter().map(ToString::to_string).collect(),
                    source: source(declaration.name.unwrap_or(declaration.declaration))?,
                    named: declaration.name.is_some(),
                    referenced: declaration.referenced,
                })
            })
            .collect::<Result<_>>()?,
        options: options
            .iter()
            .map(|(id, index)| {
                let option = &table.columns.options[*index];
                let (kind, of) = kind(option.kind);
                TableColumnOption {
                    id: (*id).to_owned(),
                    kind,
                    feature: label(option.feature),
                    of: of.map(label),
                    cells: cells(&option.cells),
                }
            })
            .collect(),
    })
}

fn kind(kind: TableColumnKind) -> (TableColumnOptionKind, Option<SymbolId>) {
    use TableColumnKind as Owned;
    use TableColumnOptionKind as Wire;
    match kind {
        Owned::CaseSubject => (Wire::CaseSubject, None),
        Owned::CaseActors => (Wire::CaseActors, None),
        Owned::CaseObjective => (Wire::CaseObjective, None),
        Owned::RequirementSubject => (Wire::RequirementSubject, None),
        Owned::RequirementActors => (Wire::RequirementActors, None),
        Owned::RequirementStakeholders => (Wire::RequirementStakeholders, None),
        Owned::RequirementConcerns => (Wire::RequirementConcerns, None),
        Owned::Documentation => (Wire::Documentation, None),
        Owned::Attribute { of } => (Wire::Attribute, Some(of)),
        Owned::Metadata { of } => (Wire::Metadata, Some(of)),
    }
}

fn address(project_uri: &str, model_digest: String, view_handle: String) -> Result<ViewAddress> {
    Ok(ViewAddress {
        project_uri: Url::parse(project_uri)
            .map_err(|error| Error::invalid_params(error.to_string()))?,
        model_digest,
        view_handle,
    })
}

fn plan_error(refused: &EditRefusal) -> Error {
    match refused {
        EditRefusal::Incomplete => refusal(
            "incomplete",
            "A file of the project has a syntax error. Fix it to change the columns.",
        ),
        EditRefusal::Library => refusal("read-only", "The view belongs to a read-only library."),
        _ => refusal(
            "unresolved",
            "The model does not say which rendering the view uses.",
        ),
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| Error::internal_error())?
}
