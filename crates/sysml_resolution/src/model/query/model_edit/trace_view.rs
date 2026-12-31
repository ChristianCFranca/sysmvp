//! The General View an `AddTraceView` edit declares: the trace of an element, or the part of it
//! that a reader chose.
//!
//! A view cannot say "whatever traces to X": a filter condition is evaluated on one element at a
//! time and does not follow a chain (KerML 7.4.9, 8.4.4.9.8). So the view names each element, and
//! its `doc` says what was chosen, for a reader to make it again when the model has grown.

use super::{EditPlan, EditRefusal, NewMember, SemanticModel};
use crate::model::query::trace::TraceIndex;
use crate::model::DeclarationId;
use crate::{SymbolId, TraceDepth, TraceScope};

/// A view of the trace of `subject`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TraceViewChoice {
    pub subject: SymbolId,
    pub scope: TraceScope,
    /// Whether the boxes have all their compartments, or only their name and text.
    pub compartments: bool,
}

const DEFINITION: &str = "StandardViewDefinitions::GeneralView";
const RENDERING: &str = "Views::asTreeDiagram";

impl<D> SemanticModel<D> {
    /// The name a view of the trace of `subject` takes, or `None` where none can be declared.
    pub(crate) fn trace_view_name(&self, subject: SymbolId) -> Option<String> {
        let subject = self.editable_declaration(subject).ok()?;
        self.normative_qualified_name(subject, 0)?;
        self.library_element(DEFINITION)?;
        self.library_element(RENDERING)?;
        let (_, owner) = self.view_place(subject);
        self.default_trace_view_name(owner, subject).ok()
    }

    fn default_trace_view_name(
        &self,
        owner: Option<DeclarationId>,
        subject: DeclarationId,
    ) -> Result<String, EditRefusal> {
        let base = format!("{}Traceability", self.view_name_base(subject));
        std::iter::once(base.clone())
            .chain((2..100).map(|ordinal| format!("{base}{ordinal}")))
            .find(|name| self.check_unknown_in(owner, name).is_ok())
            .ok_or(EditRefusal::InvalidName)
    }

    /// Whether `name` means nothing yet in `owner`. A view named as a package, or as an element
    /// around or imported there, would hide it from every reference beside the view.
    fn check_unknown_in(
        &self,
        owner: Option<DeclarationId>,
        name: &str,
    ) -> Result<(), EditRefusal> {
        let Some(symbol) = self.storage.symbols.find(name) else {
            return Ok(());
        };
        let known = self
            .lexical_candidates(owner, symbol)
            .map_err(|_| EditRefusal::Incomplete)?
            .into_iter()
            .filter_map(|candidate| self.declaration_target(candidate))
            .collect::<Vec<_>>();
        if known.is_empty() {
            Ok(())
        } else {
            Err(EditRefusal::Collision(known.into_boxed_slice()))
        }
    }

    pub(super) fn plan_trace_view(
        &self,
        choice: TraceViewChoice,
        value: Option<&str>,
        index: &TraceIndex,
    ) -> Result<EditPlan, EditRefusal> {
        let TraceViewChoice {
            subject,
            scope,
            compartments,
        } = choice;
        let declaration = self.editable_declaration(subject)?;
        let (sibling, owner) = self.view_place(declaration);
        let name = match value.map(unquoted).filter(|name| !name.is_empty()) {
            // The declaration quotes a name that is not a basic one.
            Some(name) if name.contains(char::is_control) => return Err(EditRefusal::InvalidName),
            Some(name) => {
                self.check_unknown_in(owner, name)?;
                name.to_owned()
            }
            None => self.default_trace_view_name(owner, declaration)?,
        };
        let spell = |target| self.spelled_at(owner, target);
        let library = |name| {
            self.library_element(name)
                .ok_or(EditRefusal::Unresolved)
                .and_then(spell)
        };
        let reached = self
            .trace_reach(index, subject)
            .iter()
            .filter(|reach| reach.named && scope.holds(reach))
            .map(|reach| {
                self.declaration_of(reach.identity)
                    .ok_or(EditRefusal::Unresolved)
                    .and_then(spell)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if reached.is_empty() {
            return Err(EditRefusal::NotSuggested);
        }
        let subject = spell(declaration)?;
        let member = NewMember::View {
            name: name.clone().into_boxed_str(),
            documentation: Some(description(&subject, scope).into_boxed_str()),
            definition: library(DEFINITION)?,
            exposes: std::iter::once(subject).chain(reached).collect(),
            rendering: Some(library(RENDERING)?),
            compartments: Some(compartments),
        };
        let created = match owner {
            Some(owner) => self.created_name(owner, Some(&name)),
            None => Some(name.into_boxed_str()),
        };
        Ok(EditPlan::InsertAfter {
            sibling: self
                .declaration_extent(sibling)
                .ok_or(EditRefusal::Incomplete)?,
            member,
            created,
        })
    }
}

/// A name without the quotes a reader who knows the notation may put around it.
fn unquoted(name: &str) -> &str {
    name.strip_prefix('\'')
        .and_then(|name| name.strip_suffix('\''))
        .unwrap_or(name)
        .trim()
}

/// What the `doc` of the view says: the element and the choices.
fn description(subject: &str, scope: TraceScope) -> String {
    let side = |depth| match depth {
        None => "none".to_owned(),
        Some(TraceDepth::All) => "everything".to_owned(),
        Some(TraceDepth::Levels(1)) => "1 level".to_owned(),
        Some(TraceDepth::Levels(levels)) => format!("{levels} levels"),
    };
    format!(
        "Traceability of {}. Why: {}. How: {}. Related: {}.",
        // A quoted name may hold what ends a comment.
        subject.replace("*/", "* /"),
        side(scope.why),
        side(scope.how),
        if scope.related { "shown" } else { "none" },
    )
}
