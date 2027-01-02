//! The fork's view specification: what one view usage exposes, filters and renders.
//!
//! This crate is a consumer of the `sysml_query` facade. It reads the canonical view queries --
//! `view_specification`, `view_selection`, `view_rendering`, `view_exposure_groups` and
//! `exposed_elements` -- and turns their settled facts into [`wire::ViewSpecificationDocument`],
//! the frame half of the fork's view renderer input. The drawn content is the canonical diagram
//! product (`diagram_product`); this document says *why* it contains what it contains.
//!
//! [`trace`] does the same for the Traceability Tree, from the facade's trace queries, and
//! [`model_tree`] for the tree of what a model declares.
//!
//! Nothing here evaluates a filter, resolves a name or decides membership. Each count and each
//! outcome is the answer of one facade query; this crate labels and counts those answers.

pub mod model_tree;
pub mod model_tree_search;
pub mod model_tree_wire;
pub mod table_columns_wire;
pub mod trace;
pub mod trace_wire;
pub mod wire;

use std::collections::{BTreeMap, BTreeSet};

use sysml_query::resolved_slice::{
    PublishedModel, QueryAnswer, SymbolId, ViewExposureObstacle, ViewExposureTarget,
    ViewFilterComparison, ViewFilterCondition, ViewFilterOperand, ViewFilterPredicate,
    ViewFilterSource, ViewFilterTarget, ViewSelectionOutcome,
};

use wire::{
    ComparisonOperator, ElementLabel, ExposureObstacle, ExposureSpec, ExposureTarget,
    FilterOperand, FilterOrigin, FilterPredicate, FilterSpec, FilterTarget, RenderingSpec,
    SelectionSummary, SourceRef, TreeLink, TreeSpec, ViewSpecificationDocument,
};

/// Version of the [`wire::ViewSpecificationDocument`] contract. Bump it with any change a
/// consumer of the generated bindings must act on.
pub const SCHEMA_VERSION: u32 = 2;

/// The language-server request that answers [`wire::ViewSpecificationParams`] with a
/// [`wire::ViewSpecificationResult`].
pub const VIEW_SPECIFICATION_METHOD: &str = "sysmvp/viewSpecification";

/// Why no view specification document could be built for an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewSpecificationError {
    /// The element is not a view usage of this publication.
    Unresolved,
    Ambiguous,
    Unsupported,
    /// The publication is partial where the view is declared.
    Recovery,
    Incomplete,
}

impl std::fmt::Display for ViewSpecificationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Unresolved => "the element is not a view usage of this publication",
            Self::Ambiguous => "the view's specification is ambiguous",
            Self::Unsupported => "the view's specification is not supported",
            Self::Recovery => "the view is declared in source the parser recovered",
            Self::Incomplete => "the publication is incomplete where the view is declared",
        })
    }
}

impl std::error::Error for ViewSpecificationError {}

fn settled<T>(answer: QueryAnswer<T>) -> Result<T, ViewSpecificationError> {
    match answer {
        QueryAnswer::Resolved(value) => Ok(value),
        QueryAnswer::Unresolved => Err(ViewSpecificationError::Unresolved),
        QueryAnswer::Ambiguous(_) => Err(ViewSpecificationError::Ambiguous),
        QueryAnswer::Unsupported => Err(ViewSpecificationError::Unsupported),
        QueryAnswer::Recovery => Err(ViewSpecificationError::Recovery),
        QueryAnswer::Incomplete => Err(ViewSpecificationError::Incomplete),
    }
}

/// The specification document of view usage `view`.
pub fn view_specification(
    model: &PublishedModel,
    view: SymbolId,
) -> Result<ViewSpecificationDocument, ViewSpecificationError> {
    let inspection = model.inspection();
    let specification = settled(inspection.view_specification(view).answer)?;
    let exposed = settled(inspection.exposed_elements(view).answer)?;
    let labels = Labels { model };

    let definitions = match model.types().direct_types(view).answer {
        QueryAnswer::Resolved(types) => types.iter().map(|ty| labels.of(ty.symbol)).collect(),
        // An untyped or unsettled typing leaves the frame without a definition; the product
        // carries the view kind the catalog settled.
        _ => Vec::new(),
    };

    let rendering = match inspection.view_rendering(view).answer {
        QueryAnswer::Resolved(None) => RenderingSpec::None,
        QueryAnswer::Resolved(Some(rendering)) => RenderingSpec::Resolved {
            rendering: labels.of(rendering.referenced_rendering),
            path: labels.path(view, rendering.referenced_rendering),
        },
        QueryAnswer::Unresolved => RenderingSpec::Unresolved,
        QueryAnswer::Ambiguous(_) => RenderingSpec::Ambiguous,
        QueryAnswer::Unsupported => RenderingSpec::Unsupported,
        QueryAnswer::Recovery | QueryAnswer::Incomplete => RenderingSpec::Incomplete,
    };

    let tree = inspection.tree_rendering(view).map(|rendering| {
        let mut seen = BTreeSet::new();
        // In the order of the exposes, which is the author's.
        let (symbols, elements): (Vec<_>, Vec<_>) = specification
            .exposures
            .iter()
            .filter(|exposure| !exposure.wildcard && !exposure.recursive)
            .filter_map(|exposure| match exposure.target {
                ViewExposureTarget::Resolved(target) => Some(target),
                _ => None,
            })
            .filter(|target| exposed.elements.contains(target) && seen.insert(*target))
            .filter_map(|symbol| Some((symbol, labels.of(symbol).source?)))
            .unzip();
        let place = symbols
            .iter()
            .enumerate()
            .map(|(at, symbol)| (*symbol, at))
            .collect::<BTreeMap<_, _>>();
        let links = model
            .trace()
            .ties(&symbols)
            .iter()
            .filter_map(|tie| {
                Some(TreeLink {
                    upper: *place.get(&tie.upper)?,
                    lower: *place.get(&tie.lower)?,
                    kind: trace::kind_name(tie.kind),
                    source: trace::source(model, tie.location),
                })
            })
            .collect();
        TreeSpec {
            compartments: rendering.compartments,
            elements,
            links,
        }
    });

    let final_set = exposed.elements.iter().copied().collect::<BTreeSet<_>>();
    let groups = inspection.view_exposure_groups(view);
    // The groups are published per own `expose`, in the same declaration order as the
    // specification's exposures. A count mismatch means they describe different exposes: show
    // no per-expose counts rather than pair them by position.
    let groups = (groups.len() == specification.exposures.len()).then_some(groups);
    let exposures = specification
        .exposures
        .iter()
        .enumerate()
        .map(|(index, exposure)| {
            let group = groups.as_ref().map(|groups| &groups[index]);
            ExposureSpec {
                target: match &exposure.target {
                    ViewExposureTarget::Resolved(target) => ExposureTarget::Resolved {
                        element: labels.of(*target),
                        path: labels.path(view, *target),
                    },
                    ViewExposureTarget::Ambiguous(candidates) => ExposureTarget::Ambiguous {
                        candidates: labels.all(candidates),
                    },
                    ViewExposureTarget::Unresolved => ExposureTarget::Unresolved,
                    ViewExposureTarget::Unsupported => ExposureTarget::Unsupported,
                },
                wildcard: exposure.wildcard,
                recursive: exposure.recursive,
                candidates: exposure.members.len(),
                selected: group.map(|group| group.len()),
                exposed: group.map(|group| {
                    group
                        .iter()
                        .filter(|element| final_set.contains(element))
                        .count()
                }),
                filters: exposure
                    .filters
                    .iter()
                    .map(|condition| labels.filter(condition))
                    .collect(),
            }
        })
        .collect::<Vec<_>>();

    let filters = specification
        .filters
        .iter()
        .filter(|condition| condition.source != ViewFilterSource::Expose)
        .map(|condition| labels.filter(condition))
        .collect();

    // Every distinct element an expose names is a candidate of the view's conditions; the
    // canonical selection decides each one.
    let candidates = specification
        .exposures
        .iter()
        .flat_map(|exposure| exposure.members.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut selection = SelectionSummary {
        candidates: candidates.len(),
        excluded: 0,
        undecided: 0,
        exposed: exposed.elements.len(),
    };
    for candidate in candidates {
        match inspection.view_selection(view, candidate).answer {
            QueryAnswer::Resolved(decision) => match decision.outcome {
                ViewSelectionOutcome::Included => {}
                ViewSelectionOutcome::Excluded => selection.excluded += 1,
                ViewSelectionOutcome::Indeterminate(_) => selection.undecided += 1,
            },
            _ => selection.undecided += 1,
        }
    }

    let obstacles = exposed
        .obstacles
        .iter()
        .map(|obstacle| match obstacle {
            ViewExposureObstacle::ExposureUnresolved { exposure } => {
                ExposureObstacle::ExposureUnresolved {
                    exposure: labels.of(*exposure),
                }
            }
            ViewExposureObstacle::ExposureAmbiguous {
                exposure,
                candidates,
            } => ExposureObstacle::ExposureAmbiguous {
                exposure: labels.of(*exposure),
                candidates: labels.all(candidates),
            },
            ViewExposureObstacle::ExposureUnsupported { exposure } => {
                ExposureObstacle::ExposureUnsupported {
                    exposure: labels.of(*exposure),
                }
            }
            ViewExposureObstacle::FilterUnresolved { candidate } => {
                ExposureObstacle::FilterUnresolved {
                    candidate: labels.of(*candidate),
                }
            }
            ViewExposureObstacle::FilterAmbiguous {
                candidate,
                predicates,
            } => ExposureObstacle::FilterAmbiguous {
                candidate: labels.of(*candidate),
                predicates: labels.all(predicates),
            },
            ViewExposureObstacle::FilterUnsupported { candidate } => {
                ExposureObstacle::FilterUnsupported {
                    candidate: labels.of(*candidate),
                }
            }
        })
        .collect();

    Ok(ViewSpecificationDocument {
        schema_version: SCHEMA_VERSION,
        view: labels.of(view),
        definitions,
        rendering,
        tree,
        exposures,
        filters,
        selection,
        obstacles,
    })
}

/// The document as the JSON the view renderer reads.
pub fn view_specification_json(document: &ViewSpecificationDocument) -> String {
    serde_json::to_string(document).expect("the view specification serializes")
}

struct Labels<'a> {
    model: &'a PublishedModel,
}

impl Labels<'_> {
    fn of(&self, symbol: SymbolId) -> ElementLabel {
        let inspection = match self.model.inspection().inspect(symbol).answer {
            QueryAnswer::Resolved(inspection) => Some(inspection),
            _ => None,
        };
        let source = inspection.as_ref().and_then(|inspection| {
            let uri = self.model.document_identity(inspection.location.document)?;
            let range = inspection.location.range;
            Some(SourceRef {
                uri: uri.to_owned(),
                range: [
                    range.start.line,
                    range.start.character,
                    range.end.line,
                    range.end.character,
                ],
            })
        });
        ElementLabel {
            name: self.model.symbol_name(symbol).map(str::to_owned),
            short_name: inspection
                .as_ref()
                .and_then(|inspection| inspection.short_name.as_deref().map(str::to_owned)),
            qualified_name: self.model.qualified_name(symbol).map(str::to_owned),
            source,
        }
    }

    fn all(&self, symbols: &[SymbolId]) -> Vec<ElementLabel> {
        symbols.iter().map(|symbol| self.of(*symbol)).collect()
    }

    /// The path to `target` in the text of `scope`: an expose or a render shows where its element
    /// is.
    fn path(&self, scope: SymbolId, target: SymbolId) -> String {
        self.model
            .inspection()
            .path_in(scope, target)
            .map(String::from)
            .or_else(|| self.model.qualified_name(target).map(str::to_owned))
            .unwrap_or_default()
    }

    /// The name an author writes for `target` in the text of `scope`: a condition names its
    /// metadata as the imports allow. A name that does not reach it from there (a private member)
    /// is spelled in full.
    fn spelling(&self, scope: SymbolId, target: SymbolId) -> String {
        self.model
            .inspection()
            .spelling_in(scope, target)
            .or_else(|| self.model.edits().import_path(target))
            .or_else(|| self.model.qualified_name(target).map(str::to_owned))
            .unwrap_or_default()
    }

    /// The escaped own name of `feature`, as it follows the dot of a feature chain.
    fn step(&self, feature: SymbolId) -> String {
        self.model
            .edits()
            .import_reference_spelling(feature)
            .unwrap_or_default()
    }

    fn filter(&self, condition: &ViewFilterCondition) -> FilterSpec {
        FilterSpec {
            owner: self.of(condition.owner),
            origin: match condition.source {
                ViewFilterSource::View => FilterOrigin::View,
                ViewFilterSource::Inherited => FilterOrigin::Inherited,
                ViewFilterSource::Expose => FilterOrigin::Expose,
            },
            predicate: self.predicate(condition.owner, &condition.predicate),
        }
    }

    fn predicate(&self, scope: SymbolId, predicate: &ViewFilterPredicate) -> FilterPredicate {
        match predicate {
            ViewFilterPredicate::Boolean(value) => FilterPredicate::Boolean { value: *value },
            ViewFilterPredicate::Metadata(target) => FilterPredicate::Metadata {
                target: self.target(scope, target),
            },
            ViewFilterPredicate::Compare(operator, left, right) => FilterPredicate::Compare {
                operator: match operator {
                    ViewFilterComparison::Eq => ComparisonOperator::Eq,
                    ViewFilterComparison::Ne => ComparisonOperator::Ne,
                    ViewFilterComparison::Lt => ComparisonOperator::Lt,
                    ViewFilterComparison::Le => ComparisonOperator::Le,
                    ViewFilterComparison::Gt => ComparisonOperator::Gt,
                    ViewFilterComparison::Ge => ComparisonOperator::Ge,
                },
                left: Box::new(self.operand(scope, left)),
                right: Box::new(self.operand(scope, right)),
            },
            ViewFilterPredicate::Truthy(operand) => FilterPredicate::Truthy {
                operand: Box::new(self.operand(scope, operand)),
            },
            ViewFilterPredicate::Not(operand) => FilterPredicate::Not {
                operand: Box::new(self.predicate(scope, operand)),
            },
            ViewFilterPredicate::And(left, right) => FilterPredicate::And {
                left: Box::new(self.predicate(scope, left)),
                right: Box::new(self.predicate(scope, right)),
            },
            ViewFilterPredicate::Or(left, right) => FilterPredicate::Or {
                left: Box::new(self.predicate(scope, left)),
                right: Box::new(self.predicate(scope, right)),
            },
            ViewFilterPredicate::Unsupported => FilterPredicate::Unsupported,
        }
    }

    fn target(&self, scope: SymbolId, target: &ViewFilterTarget) -> FilterTarget {
        match target {
            ViewFilterTarget::Resolved(element) => FilterTarget::Resolved {
                element: self.of(*element),
                spelling: self.spelling(scope, *element),
            },
            ViewFilterTarget::Ambiguous(candidates) => FilterTarget::Ambiguous {
                candidates: self.all(candidates),
            },
            ViewFilterTarget::Unresolved => FilterTarget::Unresolved,
            ViewFilterTarget::Unsupported => FilterTarget::Unsupported,
        }
    }

    fn operand(&self, scope: SymbolId, operand: &ViewFilterOperand) -> FilterOperand {
        match operand {
            ViewFilterOperand::Boolean(value) => FilterOperand::Boolean { value: *value },
            ViewFilterOperand::Integer(value) => FilterOperand::Integer { value: *value },
            ViewFilterOperand::Real(value) => FilterOperand::Real { value: *value },
            ViewFilterOperand::String(value) => FilterOperand::String {
                value: value.to_string(),
            },
            ViewFilterOperand::Element(element) => FilterOperand::Element {
                element: self.of(*element),
                spelling: self.spelling(scope, *element),
            },
            ViewFilterOperand::MetadataFeature { metadata, feature } => {
                FilterOperand::MetadataFeature {
                    metadata: self.of(*metadata),
                    feature: self.of(*feature),
                    metadata_spelling: self.spelling(scope, *metadata),
                    feature_spelling: self.step(*feature),
                }
            }
            ViewFilterOperand::Unsettled(target) => FilterOperand::Unsettled {
                target: self.target(scope, target),
            },
        }
    }
}
