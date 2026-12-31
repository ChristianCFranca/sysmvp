//! Where the columns of a table are declared, and what an edit of them has to respect.
//!
//! The columns of a table are the column views of its rendering: written in the view's own
//! `render`, or in a `rendering` that several views may use. This module says which of those is
//! the place to change, for the editor layer to write the columns there.

use super::EditRefusal;
use crate::model::resolver::SemanticModel;
use crate::model::{DeclarationId, DeclarationKind};
use crate::{SourceLocation, SymbolId};

/// The authored places an edit of a table's columns reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumnsPlan {
    pub symbol: SymbolId,
    /// The view's whole declaration.
    pub view: SourceLocation,
    /// The view's own `render` member. `None` when the view inherits its rendering.
    pub render: Option<SymbolId>,
    pub render_declaration: Option<SourceLocation>,
    /// The declared `rendering` the view uses, unless that is the library's table itself.
    pub rendering: Option<TableRendering>,
    /// The library's table, which a view names in its `render`.
    pub table: SymbolId,
    pub columns: Box<[TableColumnDeclaration]>,
    /// Names a rendering has already, so no column can take them.
    pub taken_names: Box<[Box<str>]>,
}

impl TableColumnsPlan {
    /// The library's rendering of a table (SysML 9.2.19.2.1).
    pub(crate) const TABLE: &'static str = "Views::asElementTable";
}

/// A `rendering` that declares the columns of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRendering {
    pub symbol: SymbolId,
    pub declaration: SourceLocation,
    /// The outermost package of a rendering declared in a library document, which an edit never
    /// changes. `None` in the project.
    pub library: Option<SymbolId>,
    /// Whether every column of the table is a member of this rendering, so that changing it is
    /// enough. Columns can also come from the view, or from a rendering this one specializes.
    pub holds_columns: bool,
    /// The other views, view definitions and renderings that use it.
    pub shared_by: Box<[SymbolId]>,
}

/// One column as declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumnDeclaration {
    pub symbol: SymbolId,
    /// The view or rendering whose `render` or `rendering` holds it.
    pub owner: SymbolId,
    pub declaration: SourceLocation,
    /// The declared name; `None` for a column without one of its own.
    pub name: Option<SourceLocation>,
    /// Whether anything else in the model refers to it, so that it can be neither renamed nor
    /// removed on its own.
    pub referenced: bool,
    /// Each `expose` it writes that names one element, with that element.
    pub exposes: Box<[(SourceLocation, SymbolId)]>,
}

impl<D> SemanticModel<D> {
    /// Plan an edit of the columns of the table `view` shows, now `columns`.
    pub(crate) fn plan_table_columns(
        &self,
        view: SymbolId,
        columns: &[SymbolId],
    ) -> Result<TableColumnsPlan, EditRefusal> {
        if !self.metadata.completeness.is_complete() {
            return Err(EditRefusal::Incomplete);
        }
        let view_declaration = self.editable_declaration(view)?;
        let rendering = match self.view_rendering(view).answer {
            crate::QueryAnswer::Resolved(Some(rendering)) => rendering,
            crate::QueryAnswer::Resolved(None) => return Err(EditRefusal::Absent),
            crate::QueryAnswer::Ambiguous(_) => return Err(EditRefusal::Ambiguous),
            _ => return Err(EditRefusal::Unresolved),
        };
        let single = |symbol| {
            self.single_declaration::<()>(symbol)
                .map_err(|_| EditRefusal::Unresolved)
        };
        let table = self
            .library_element(TableColumnsPlan::TABLE)
            .ok_or(EditRefusal::Unresolved)?;
        let own = single(rendering.owned_rendering)?;
        let render = (self.owner_of(own) == Some(view_declaration)).then_some(own);
        let referenced = single(rendering.referenced_rendering)?;

        let columns = columns
            .iter()
            .map(|column| self.column_declaration(*column))
            .collect::<Result<Box<[_]>, _>>()?;
        let rendering = (referenced != table && referenced != own)
            .then(|| {
                Ok::<_, EditRefusal>(TableRendering {
                    symbol: rendering.referenced_rendering,
                    declaration: self
                        .declaration_extent(referenced)
                        .ok_or(EditRefusal::Incomplete)?,
                    library: (!self.is_workspace_declaration(referenced))
                        .then(|| self.outermost_named(referenced))
                        .and_then(|package| self.symbol_id(package)),
                    holds_columns: columns
                        .iter()
                        .all(|column| column.owner == rendering.referenced_rendering),
                    shared_by: self.rendering_users(referenced, view_declaration),
                })
            })
            .transpose()?;
        let taken_names = self
            .effective_usage_members(table)
            .into_iter()
            .filter_map(|member| self.effective_name(member))
            .map(Box::from)
            .collect::<std::collections::BTreeSet<_>>();
        Ok(TableColumnsPlan {
            symbol: view,
            view: self
                .declaration_extent(view_declaration)
                .ok_or(EditRefusal::Incomplete)?,
            render: render.and_then(|render| self.symbol_id(render)),
            render_declaration: render
                .map(|render| {
                    self.declaration_extent(render)
                        .ok_or(EditRefusal::Incomplete)
                })
                .transpose()?,
            rendering,
            table: self.symbol_id(table).ok_or(EditRefusal::Unresolved)?,
            columns,
            taken_names: taken_names.into_iter().collect(),
        })
    }

    fn column_declaration(&self, column: SymbolId) -> Result<TableColumnDeclaration, EditRefusal> {
        let id = self
            .single_declaration::<()>(column)
            .map_err(|_| EditRefusal::Unresolved)?;
        let declaration = self.declaration_extent(id).ok_or(EditRefusal::Incomplete)?;
        let outside = match self.references(column, false).answer {
            crate::QueryAnswer::Resolved(references) => references.iter().any(|reference| {
                reference.document != declaration.document
                    || reference.range.start < declaration.range.start
                    || reference.range.end > declaration.range.end
            }),
            _ => true,
        };
        Ok(TableColumnDeclaration {
            symbol: column,
            owner: self
                .owner_of(id)
                .and_then(|owner| self.symbol_id(owner))
                .ok_or(EditRefusal::Unresolved)?,
            declaration,
            name: self.declaration_target(id).map(|target| target.location),
            referenced: outside,
            exposes: self
                .view_exposures(id)
                .into_iter()
                .filter_map(|exposure| {
                    let members = self.exposure_members(exposure);
                    let crate::model::query::ExposureTarget::Resolved(target) = members.target
                    else {
                        return None;
                    };
                    (!members.wildcard && !members.recursive && !members.filtered)
                        .then_some((self.declaration_extent(exposure)?, self.symbol_id(target)?))
                })
                .collect(),
        })
    }

    /// The other views, view definitions and renderings that show what `rendering` declares.
    fn rendering_users(&self, rendering: DeclarationId, except: DeclarationId) -> Box<[SymbolId]> {
        let mut users = self
            .reverse_references
            .references(rendering)
            .iter()
            .filter_map(|reference| self.storage.references.get(reference.index()))
            .filter_map(|reference| {
                // `render x;` belongs to the view it is written in; `rendering y :> x` is itself
                // what uses `x`.
                std::iter::successors(Some(reference.source), |id| self.owner_of(*id)).find(|id| {
                    self.storage.declaration(*id).is_some_and(|declaration| {
                        matches!(
                            declaration.kind,
                            DeclarationKind::ViewUsage | DeclarationKind::ViewDefinition
                        ) || declaration.kind == DeclarationKind::RenderingUsage
                            && declaration.name.resolved().is_some()
                    })
                })
            })
            .filter(|user| *user != except && *user != rendering)
            .collect::<Vec<_>>();
        users.sort();
        users.dedup();
        users
            .into_iter()
            .filter_map(|user| self.symbol_id(user))
            .collect()
    }

    fn owner_of(&self, id: DeclarationId) -> Option<DeclarationId> {
        self.storage
            .declaration(id)
            .and_then(|declaration| declaration.owner)
    }

    /// The outermost owner of `id` with a name, or `id` itself.
    fn outermost_named(&self, id: DeclarationId) -> DeclarationId {
        std::iter::successors(Some(id), |id| self.owner_of(*id))
            .take_while(|id| !self.qualified_name(*id).is_empty())
            .last()
            .unwrap_or(id)
    }

    /// How text inside `scope` names `element`: by the `usual` name of a library element, where a
    /// package of the project does not hide it.
    pub(crate) fn path_from(
        &self,
        scope: DeclarationId,
        element: DeclarationId,
        usual: Option<&str>,
    ) -> Option<Box<str>> {
        let Some(usual) = usual else {
            return self.reference_spelling(scope, element);
        };
        let found = self
            .resolve_qualifier_scopes(Some(scope), usual)
            .is_ok_and(|found| found == [element]);
        Some(if found {
            usual.into()
        } else {
            format!("$::{usual}").into()
        })
    }

    /// What the `expose` declared as `exposure` names, as written.
    pub(crate) fn exposed_path(&self, exposure: SymbolId) -> Option<Box<str>> {
        self.outgoing_reference_ids(self.declaration_of(exposure)?)
            .iter()
            .filter_map(|reference| self.storage.references.get(reference.index()))
            .find(|reference| reference.kind == crate::model::ReferenceKind::ViewExpose)
            .map(|reference| self.authored_path(reference.path).into())
    }
}
