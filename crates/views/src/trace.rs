//! The Traceability Tree document: the trace queries of the facade, labelled for a reader.

use std::collections::BTreeMap;

use sysml_query::resolved_slice::{
    ElementKind, PublishedModel, QueryAnswer, QueryOutcome, SourceLocation, SymbolId, SymbolToken,
    TextPosition, TraceDepth, TraceElement, TraceFocus, TraceGap, TraceGeneral, TraceGeneralKind,
    TraceKind, TraceLateralRole, TraceLevel, TraceNeighbour, TraceRelation, TraceScope, TraceSide,
    TraceTarget, TraceViewChoice,
};

use crate::trace_wire::{
    TraceAt, TraceDepthChoice, TraceElementLabel, TraceFocusDocument, TraceFocusResult,
    TraceGapName, TraceGeneralLabel, TraceGeneralName, TraceKindName, TraceLevelDocument,
    TraceLevelsResult, TracePlace, TraceReachDocument, TraceRelatedRow, TraceRelationLabel,
    TraceRole, TraceRow, TraceScopeDocument, TraceScopeResult, TraceSideName, TraceTargetLabel,
    TraceTypeLabel, TraceViewParams,
};
use crate::wire::SourceRef;

/// The language-server request that answers [`crate::trace_wire::TraceFocusParams`].
pub const TRACE_FOCUS_METHOD: &str = "sysmvp/traceFocus";
/// The language-server request that answers [`crate::trace_wire::TraceLevelsParams`].
pub const TRACE_LEVELS_METHOD: &str = "sysmvp/traceLevels";
/// The language-server request that answers [`crate::trace_wire::TraceScopeParams`].
pub const TRACE_SCOPE_METHOD: &str = "sysmvp/traceScope";
/// The language-server request that answers [`crate::trace_wire::TraceViewParams`].
pub const TRACE_VIEW_METHOD: &str = "sysmvp/traceView";

/// The rows of one level a client gets for each kind of relationship. A reader does not scroll past
/// them, and what a level says about another kind must not fall behind them.
pub const MAX_ROWS: usize = 500;

/// The trace of the element at `at` in `document`.
pub fn trace_focus(model: &PublishedModel, document: &str, at: &TraceAt) -> TraceFocusResult {
    let focus = focus_at(model, document, at);
    TraceFocusResult {
        model_digest: digest(model),
        focus: focus.and_then(|focus| focus_document(model, &focus)),
    }
}

fn focus_at(model: &PublishedModel, document: &str, at: &TraceAt) -> Option<TraceFocus> {
    match at {
        TraceAt::Position { line, character } => settled(model.trace().focus_at(
            document,
            TextPosition {
                line: *line,
                character: *character,
            },
        ))
        .flatten(),
        TraceAt::Element { token } => {
            symbol(model, token).and_then(|symbol| settled(model.trace().focus(symbol)))
        }
    }
}

/// What a view of the trace of the element at `at` in `document` can show.
pub fn trace_scope(model: &PublishedModel, document: &str, at: &TraceAt) -> TraceScopeResult {
    let subject = match focus_at(model, document, at) {
        Some(TraceFocus::Element(symbol)) => Some(symbol),
        _ => None,
    };
    TraceScopeResult {
        model_digest: digest(model),
        scope: subject.and_then(|subject| {
            Some(TraceScopeDocument {
                element: element(model, subject)?,
                view_name: model.edits().trace_view_name(subject),
                reach: model
                    .trace()
                    .reach(subject)
                    .iter()
                    .map(|reach| TraceReachDocument {
                        why: reach.why,
                        how: reach.how,
                        related: reach.related,
                        named: reach.named,
                    })
                    .collect(),
            })
        }),
    }
}

/// The view `params` choose, for the edit that declares it. `None` when the element is no longer
/// declared.
pub fn trace_view_choice(
    model: &PublishedModel,
    params: &TraceViewParams,
) -> Option<TraceViewChoice> {
    let depth = |choice| match choice {
        TraceDepthChoice::Nothing | TraceDepthChoice::Levels { count: 0 } => None,
        TraceDepthChoice::Everything => Some(TraceDepth::All),
        TraceDepthChoice::Levels { count } => Some(TraceDepth::Levels(count)),
    };
    Some(TraceViewChoice {
        subject: symbol(model, &params.token)?,
        scope: TraceScope {
            why: depth(params.why),
            how: depth(params.how),
            related: params.related,
        },
        compartments: params.compartments,
    })
}

/// The next level on `side` of each of `elements`. An element that is no longer declared
/// has an empty level.
pub fn trace_levels(
    model: &PublishedModel,
    side: TraceSideName,
    elements: &[TracePlace],
) -> TraceLevelsResult {
    let side = match side {
        TraceSideName::Why => TraceSide::Why,
        TraceSideName::How => TraceSide::How,
    };
    TraceLevelsResult {
        model_digest: digest(model),
        levels: elements
            .iter()
            .map(|TracePlace { token, within }| {
                let within = within.iter().map(|token| symbol(model, token));
                symbol(model, token)
                    .zip(within.collect::<Option<Vec<_>>>())
                    .map(|(symbol, within)| level(model, symbol, &within, side))
                    .unwrap_or_default()
            })
            .collect(),
    }
}

pub(crate) fn digest(model: &PublishedModel) -> String {
    model.publication().model_digest().to_string()
}

fn settled<T>(outcome: QueryOutcome<T>) -> Option<T> {
    match outcome.answer {
        QueryAnswer::Resolved(value) => Some(value),
        _ => None,
    }
}

fn symbol(model: &PublishedModel, token: &str) -> Option<SymbolId> {
    model.resolve_token(&SymbolToken::from_encoded(token))
}

fn focus_document(model: &PublishedModel, focus: &TraceFocus) -> Option<TraceFocusDocument> {
    let (symbol, relation) = match focus {
        TraceFocus::Element(symbol) => (*symbol, None),
        TraceFocus::Relation(relation) => (relation.identity?, Some(relation)),
    };
    let related = settled(model.trace().laterals(symbol)).unwrap_or_default();
    Some(TraceFocusDocument {
        element: element(model, symbol)?,
        relation: relation.map(|relation| relation_label(model, relation)),
        generals: model
            .trace()
            .generals(symbol)
            .iter()
            .filter_map(|general| general_label(model, general))
            .collect(),
        why: level(model, symbol, &[], TraceSide::Why),
        how: level(model, symbol, &[], TraceSide::How),
        related: related
            .iter()
            .take(MAX_ROWS)
            .filter_map(|lateral| {
                Some(TraceRelatedRow {
                    relation: relation_label(model, &lateral.relation),
                    target: target(model, &lateral.target)?,
                    path: lateral.path.as_deref().map(str::to_owned),
                    own_path: lateral.own_path.as_deref().map(str::to_owned),
                    via: lateral.via.and_then(|via| name(model, via)),
                    role: match lateral.role {
                        TraceLateralRole::Supplier => TraceRole::Supplier,
                        TraceLateralRole::Client => TraceRole::Client,
                        TraceLateralRole::Peer => TraceRole::Peer,
                    },
                })
            })
            .collect(),
    })
}

fn general_label(model: &PublishedModel, general: &TraceGeneral) -> Option<TraceGeneralLabel> {
    let trace = model.trace();
    let name = trace.spelling(general.identity)?;
    let owner = general.owner.and_then(|owner| trace.spelling(owner));
    Some(TraceGeneralLabel {
        relation: match general.kind {
            TraceGeneralKind::Specializes => TraceGeneralName::Specializes,
            TraceGeneralKind::Subsets => TraceGeneralName::Subsets,
            TraceGeneralKind::Redefines => TraceGeneralName::Redefines,
            TraceGeneralKind::References => TraceGeneralName::References,
        },
        token: model.symbol_token(general.identity)?.into_string(),
        name: match owner {
            Some(owner) => format!("{owner}::{name}"),
            None => name.into_owned(),
        },
        source: source(model, general.location),
    })
}

fn level(
    model: &PublishedModel,
    symbol: SymbolId,
    within: &[SymbolId],
    side: TraceSide,
) -> TraceLevelDocument {
    let TraceLevel { neighbours, gaps } =
        settled(model.trace().level(symbol, within, side)).unwrap_or_default();
    let mut counts = BTreeMap::<TraceKind, usize>::new();
    let shown: Vec<_> = neighbours
        .iter()
        .filter(|neighbour| {
            let count = counts.entry(neighbour.relation.kind).or_default();
            *count += 1;
            *count <= MAX_ROWS
        })
        .collect();
    TraceLevelDocument {
        omitted: neighbours.len() - shown.len(),
        rows: shown
            .into_iter()
            .filter_map(|neighbour| row(model, neighbour))
            .collect(),
        gaps: gaps.iter().copied().map(gap).collect(),
    }
}

fn row(model: &PublishedModel, neighbour: &TraceNeighbour) -> Option<TraceRow> {
    Some(TraceRow {
        relation: relation_label(model, &neighbour.relation),
        target: target(model, &neighbour.target)?,
        path: neighbour.path.as_deref().map(str::to_owned),
        own_path: neighbour.own_path.as_deref().map(str::to_owned),
        within: neighbour
            .within
            .iter()
            .filter_map(|feature| Some(model.symbol_token(*feature)?.into_string()))
            .collect(),
        via: neighbour.via.and_then(|via| name(model, via)),
        continues: neighbour.continues,
        gaps: neighbour.gaps.iter().copied().map(gap).collect(),
    })
}

fn gap(gap: TraceGap) -> TraceGapName {
    match gap {
        TraceGap::ChainStops => TraceGapName::ChainStops,
        TraceGap::NotSatisfied => TraceGapName::NotSatisfied,
        TraceGap::NotVerified => TraceGapName::NotVerified,
    }
}

pub(crate) fn kind_name(kind: TraceKind) -> TraceKindName {
    match kind {
        TraceKind::Perform => TraceKindName::Perform,
        TraceKind::Exhibit => TraceKindName::Exhibit,
        TraceKind::Call => TraceKindName::Call,
        TraceKind::Include => TraceKindName::Include,
        TraceKind::Allocation => TraceKindName::Allocation,
        TraceKind::Refinement => TraceKindName::Refinement,
        TraceKind::Satisfy => TraceKindName::Satisfy,
        TraceKind::NotSatisfy => TraceKindName::NotSatisfy,
        TraceKind::Derivation => TraceKindName::Derivation,
        TraceKind::Frame => TraceKindName::Frame,
        TraceKind::Verification => TraceKindName::Verification,
        TraceKind::Subrequirement => TraceKindName::Subrequirement,
        TraceKind::Step => TraceKindName::Step,
        TraceKind::Usage => TraceKindName::Usage,
        TraceKind::Specialization => TraceKindName::Specialization,
        TraceKind::Dependency => TraceKindName::Dependency,
        TraceKind::Connection => TraceKindName::Connection,
    }
}

fn relation_label(model: &PublishedModel, relation: &TraceRelation) -> TraceRelationLabel {
    TraceRelationLabel {
        kind: kind_name(relation.kind),
        keyword: relation.keyword.as_deref().map(str::to_owned),
        source: source(model, relation.location),
    }
}

fn target(model: &PublishedModel, target: &TraceTarget) -> Option<TraceTargetLabel> {
    Some(match target {
        TraceTarget::Element(symbol) => TraceTargetLabel::Resolved {
            element: element(model, *symbol)?,
        },
        TraceTarget::Unresolved { authored } => TraceTargetLabel::Unresolved {
            authored: authored.to_string(),
        },
    })
}

fn name(model: &PublishedModel, symbol: SymbolId) -> Option<String> {
    model
        .trace()
        .element(symbol)
        .and_then(|element| element.name.or(element.short_name))
        .map(String::from)
}

pub(crate) fn source(model: &PublishedModel, location: SourceLocation) -> SourceRef {
    let range = location.range;
    SourceRef {
        uri: model
            .document_identity(location.document)
            .unwrap_or_default()
            .to_owned(),
        range: [
            range.start.line,
            range.start.character,
            range.end.line,
            range.end.character,
        ],
    }
}

fn element(model: &PublishedModel, symbol: SymbolId) -> Option<TraceElementLabel> {
    let TraceElement {
        identity,
        kind,
        name,
        short_name,
        types,
        documentation,
        owners,
        location,
    } = model.trace().element(symbol)?;
    let is = |general| kind.conforms_to(general);
    Some(TraceElementLabel {
        token: model.symbol_token(identity)?.into_string(),
        kind: kind_label(kind),
        name: name.map(String::from),
        short_name: short_name.map(String::from),
        types: types
            .iter()
            .filter_map(|definition| {
                Some(TraceTypeLabel {
                    name: model.trace().spelling(definition.identity)?.into_owned(),
                    source: source(model, definition.location),
                })
            })
            .collect(),
        doc: documentation
            .and_then(|text| model.text(text))
            .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|text| !text.is_empty()),
        owners: owners.iter().map(|name| name.to_string()).collect(),
        is_package: is(ElementKind::Package) || kind == ElementKind::Namespace,
        is_origin: is(ElementKind::ConcernUsage)
            || is(ElementKind::ConcernDefinition)
            || is(ElementKind::UseCaseUsage)
            || is(ElementKind::UseCaseDefinition),
        source: source(model, location),
    })
}

/// How the notation spells a kind: `PartDefinition` is `part def`, `UseCaseUsage` is `use case`.
fn kind_label(kind: ElementKind) -> String {
    let metaclass = match kind {
        ElementKind::VerificationCaseDefinition => return "verification def".to_owned(),
        ElementKind::VerificationCaseUsage => return "verification".to_owned(),
        ElementKind::AnalysisCaseDefinition => return "analysis def".to_owned(),
        ElementKind::AnalysisCaseUsage => return "analysis".to_owned(),
        ElementKind::CalculationDefinition => return "calc def".to_owned(),
        ElementKind::CalculationUsage => return "calc".to_owned(),
        ElementKind::EnumerationDefinition => return "enum def".to_owned(),
        ElementKind::EnumerationUsage => return "enum".to_owned(),
        ElementKind::ReferenceUsage => return "ref".to_owned(),
        // These declare the element they relate: `perform action a`, `satisfy requirement r`.
        ElementKind::PerformActionUsage => return "action".to_owned(),
        ElementKind::ExhibitStateUsage => return "state".to_owned(),
        ElementKind::SatisfyRequirementUsage => return "requirement".to_owned(),
        other => other.as_str(),
    };
    let (stem, suffix) = match metaclass.strip_suffix("Definition") {
        Some(stem) => (stem, " def"),
        None => (metaclass.strip_suffix("Usage").unwrap_or(metaclass), ""),
    };
    let mut label = String::new();
    for character in stem.chars() {
        if character.is_uppercase() && !label.is_empty() {
            label.push(' ');
        }
        label.extend(character.to_lowercase());
    }
    label + suffix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_read_as_the_notation_spells_them() {
        for (kind, label) in [
            (ElementKind::PartDefinition, "part def"),
            (ElementKind::PartUsage, "part"),
            (ElementKind::UseCaseUsage, "use case"),
            (ElementKind::RequirementUsage, "requirement"),
            (ElementKind::VerificationCaseUsage, "verification"),
            (ElementKind::Dependency, "dependency"),
        ] {
            assert_eq!(kind_label(kind), label);
        }
    }
}
