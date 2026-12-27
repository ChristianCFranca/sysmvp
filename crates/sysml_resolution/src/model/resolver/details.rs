//! Assembly of the published element-details answer.
//!
//! Every field is read from an index this publication settled before it became visible. Nothing
//! here traverses the model, resolves a name, evaluates an expression or infers a type: the
//! relationship families read the reference table through the per-declaration ranges, the
//! effective types and inherited features read the type index, and both evaluation channels read
//! the same evaluation fact `inspect` reads.

use crate::details::{
    ConnectedElement, EffectiveTypeEntry, EffectiveTyping, ElementDetails, ElementDetailsAt,
    InheritedFeature, ReferencedDetails, RelationshipFamily, RelationshipOutcome, ViewRendering,
    ViewSelection, ViewSelectionObstacle, ViewSelectionOutcome,
};
use crate::evaluation::{AnalysisEvaluation, EvaluatedScalar, EvaluationState};
use crate::index::documents::leaf_ranges_containing;
use crate::index::types;
use crate::inspection::SymbolEntry;
use crate::lower::facts::AuthoredReference;
use crate::lower::facts::FilterForm;
use crate::lower::facts::FilterPredicate;
use crate::lower::facts::{FilterCompareOp, FilterOperand};
use crate::model::element_kind;
use crate::model::query::ExposureTarget;
use crate::model::render as writer;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::AuthoredReferenceId;
use crate::model::DeclarationId;
use crate::model::ReferenceKind;
use crate::resolve::results::ResolutionStatus;
use crate::type_query::EffectiveTypeOrigin;
use crate::ElementKind;
use crate::OccurrenceRole;
use crate::QueryAnswer;
use crate::QueryOutcome;
use crate::RelationshipProvenance;
use crate::SourceLocation;
use crate::SymbolId;
use crate::TextPosition;

/// The relationship families an element-details answer reports separately.
///
/// `Subsetting` deliberately spans `subsets`, `references` and `crosses`: KerML makes all three
/// `Subsetting`, and reporting them apart would make an inspector show three families where the
/// specification has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    Typing,
    Specialization,
    Subsetting,
    Redefinition,
}

pub(crate) enum PredicateTruth {
    True,
    False,
    Indeterminate(Vec<ViewSelectionObstacle>),
}

impl From<bool> for PredicateTruth {
    fn from(value: bool) -> Self {
        if value {
            Self::True
        } else {
            Self::False
        }
    }
}

impl PredicateTruth {
    pub(crate) fn not(self) -> Self {
        match self {
            Self::True => Self::False,
            Self::False => Self::True,
            Self::Indeterminate(obstacles) => Self::Indeterminate(obstacles),
        }
    }
    pub(crate) fn and(left: Self, right: Self) -> Self {
        match (left, right) {
            (Self::False, _) | (_, Self::False) => Self::False,
            (Self::True, Self::True) => Self::True,
            (Self::Indeterminate(mut left), Self::Indeterminate(right)) => {
                left.extend(right);
                Self::Indeterminate(left)
            }
            (Self::Indeterminate(obstacles), _) | (_, Self::Indeterminate(obstacles)) => {
                Self::Indeterminate(obstacles)
            }
        }
    }

    pub(crate) fn or(left: Self, right: Self) -> Self {
        match (left, right) {
            (Self::True, _) | (_, Self::True) => Self::True,
            (Self::False, Self::False) => Self::False,
            (Self::Indeterminate(mut left), Self::Indeterminate(right)) => {
                left.extend(right);
                Self::Indeterminate(left)
            }
            (Self::Indeterminate(obstacles), _) | (_, Self::Indeterminate(obstacles)) => {
                Self::Indeterminate(obstacles)
            }
        }
    }
}

impl Family {
    pub(crate) fn accepts(self, kind: ReferenceKind) -> bool {
        match self {
            Self::Typing => kind == ReferenceKind::FeatureTyping,
            Self::Specialization => kind == ReferenceKind::Subclassification,
            Self::Subsetting => matches!(
                kind,
                ReferenceKind::Subsetting | ReferenceKind::References | ReferenceKind::Crosses
            ),
            Self::Redefinition => kind == ReferenceKind::Redefinition,
        }
    }
}

/// What one authored reference settled to, reduced to what a family summary needs.
pub(crate) enum ReferenceOutcome {
    Resolved(DeclarationId),
    Ambiguous(Vec<DeclarationId>),
    Unresolved,
    Unsupported,
}

/// Whether an element's kind makes its expression a verdict or a computed analysis result.
///
/// A closed set rather than a shape test. `constraint def` and `calc def` are excluded on purpose:
/// a definition states what would be evaluated, and publishing a verdict for it would report the
/// definition as passing or failing rather than its usages.
pub(crate) fn is_verdict_bearing(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::AnalysisCaseDefinition
            | ElementKind::AnalysisCaseUsage
            | ElementKind::VerificationCaseDefinition
            | ElementKind::VerificationCaseUsage
            | ElementKind::RequirementDefinition
            | ElementKind::RequirementUsage
            | ElementKind::ConstraintUsage
            | ElementKind::AssertConstraintUsage
    )
}

impl<D> SemanticModel<D> {
    pub(crate) fn view_rendering(&self, view: SymbolId) -> QueryOutcome<Option<ViewRendering>> {
        let view_id = match self.single_declaration(view) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };
        if !matches!(
            self.storage
                .declaration(view_id)
                .map(|declaration| declaration.kind),
            Some(
                crate::model::DeclarationKind::ViewDefinition
                    | crate::model::DeclarationKind::ViewUsage
            )
        ) {
            return self.query_outcome(QueryAnswer::Unsupported);
        }
        let is_rendering = |member: &DeclarationId| {
            self.effective_membership_role(*member) == Some(crate::MembershipRole::ViewRendering)
        };
        let mut members = self
            .child_declarations(view_id)
            .iter()
            .copied()
            .filter(is_rendering)
            .collect::<Vec<_>>();
        if members.is_empty() {
            members.extend(
                self.effective_usage_members(view_id)
                    .into_iter()
                    .filter(is_rendering),
            );
        }
        let mut renderings = Vec::new();
        let mut unsettled = false;
        let mut ambiguous = false;
        for member in members {
            let Some(owned_rendering) = self.symbol_id(member) else {
                unsettled = true;
                continue;
            };
            let Some(membership) = crate::MembershipId::from_index(member.index()) else {
                unsettled = true;
                continue;
            };
            let referenced = match self
                .storage
                .declaration_facts(member)
                .and_then(|facts| facts.view_rendering_reference)
            {
                None => vec![member],
                Some(reference) => match self.resolution.outcome(reference) {
                    Some(ResolutionStatus::Resolved(target)) => vec![target],
                    Some(ResolutionStatus::Ambiguous(range)) => {
                        ambiguous = true;
                        self.resolution.ambiguous_candidates(range).to_vec()
                    }
                    _ => {
                        unsettled = true;
                        Vec::new()
                    }
                },
            };
            for target in referenced {
                if !self.storage.declaration(target).is_some_and(|declaration| {
                    declaration.kind == crate::model::DeclarationKind::RenderingUsage
                }) {
                    unsettled = true;
                    continue;
                }
                let Some(referenced_rendering) = self.symbol_id(target) else {
                    unsettled = true;
                    continue;
                };
                renderings.push(ViewRendering {
                    membership,
                    owned_rendering,
                    referenced_rendering,
                    owned_body_members: self
                        .symbols(self.child_declarations(member).iter().copied()),
                    body_members: self.symbols(self.child_declarations(target).iter().copied()),
                });
            }
        }
        match (renderings.len(), unsettled, ambiguous) {
            (0, false, false) => self.resolved_outcome(None),
            (1, false, false) => self.resolved_outcome(renderings.pop()),
            (_, true, _) => self.query_outcome(QueryAnswer::Unresolved),
            _ => self.query_outcome(QueryAnswer::Ambiguous(
                renderings
                    .into_iter()
                    .map(Some)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )),
        }
    }

    pub(crate) fn view_selection(
        &self,
        view: SymbolId,
        candidate: SymbolId,
    ) -> QueryOutcome<ViewSelection> {
        let view_id = match self.single_declaration(view) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };
        let candidate_id = match self.single_declaration(candidate) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };

        let metadata = self.filter_metadata_targets(candidate_id);
        let candidate_kind = self
            .storage
            .declaration(candidate_id)
            .map(|declaration| crate::model::element_kind::element_kind(declaration.kind));

        let conditions = self
            .effective_view_filters(view_id)
            .into_iter()
            .map(|(condition, _)| condition)
            .collect::<Vec<_>>();

        let mut obstacles = Vec::new();
        for condition in conditions {
            match self.evaluate_view_predicate(
                condition.owner,
                &condition.predicate,
                &metadata,
                candidate_kind,
                candidate_id,
            ) {
                PredicateTruth::True => {}
                PredicateTruth::False => {
                    return self.resolved_outcome(ViewSelection {
                        view,
                        candidate,
                        outcome: ViewSelectionOutcome::Excluded,
                    });
                }
                PredicateTruth::Indeterminate(mut condition_obstacles) => {
                    obstacles.append(&mut condition_obstacles);
                }
            }
        }
        obstacles.sort();
        obstacles.dedup();
        self.resolved_outcome(ViewSelection {
            view,
            candidate,
            outcome: if obstacles.is_empty() {
                ViewSelectionOutcome::Included
            } else {
                ViewSelectionOutcome::Indeterminate(obstacles.into_boxed_slice())
            },
        })
    }

    /// The `filter` conditions a view applies, with the declaration each comes from: the view's
    /// own first, then those of its types and their supertypes, breadth first (SysML 8.3.26.11,
    /// `ViewUsage::viewCondition` includes the inherited `viewConditions`). Each owner appears once.
    pub(crate) fn effective_view_filters(
        &self,
        view: DeclarationId,
    ) -> Vec<(&crate::index::expressions::SettledFilter, ViewFilterSource)> {
        let mut owners = std::collections::VecDeque::from([view]);
        owners.extend(
            self.types
                .direct_types(view)
                .iter()
                .map(|(target, _)| *target),
        );
        let mut visited = std::collections::BTreeSet::new();
        let mut conditions = Vec::new();
        while let Some(owner) = owners.pop_front() {
            if !visited.insert(owner) {
                continue;
            }
            let source = if owner == view {
                ViewFilterSource::Own
            } else {
                ViewFilterSource::Inherited
            };
            conditions.extend(
                self.expressions
                    .filters_for(owner)
                    .iter()
                    .filter(|filter| filter.form == FilterForm::View)
                    .map(|filter| (filter, source)),
            );
            owners.extend(
                self.types
                    .supertypes(owner)
                    .iter()
                    .map(|(target, _)| *target),
            );
        }
        conditions
    }

    /// Whether the bracketed filter conditions of one `expose` (`expose X::**[@Safety]`) select
    /// `candidate`. Every condition must hold (KerML 7.4.14: a filtered import is a sequence of
    /// filter conditions); a condition that cannot be decided keeps its obstacle.
    pub(crate) fn expose_filter_truth(
        &self,
        exposure: DeclarationId,
        candidate: DeclarationId,
    ) -> PredicateTruth {
        self.bracket_filter_truth(exposure, FilterForm::Expose, candidate)
    }

    /// Whether the bracketed filter conditions of `form` owned by `owner` (an `expose` or an
    /// `import X::*[...]`) select `candidate`.
    pub(crate) fn bracket_filter_truth(
        &self,
        owner: DeclarationId,
        form: FilterForm,
        candidate: DeclarationId,
    ) -> PredicateTruth {
        let exposure = owner;
        let metadata = self.filter_metadata_targets(candidate);
        let candidate_kind = self
            .storage
            .declaration(candidate)
            .map(|declaration| crate::model::element_kind::element_kind(declaration.kind));
        self.expressions
            .filters_for(exposure)
            .iter()
            .filter(|filter| filter.form == form)
            .fold(PredicateTruth::True, |truth, filter| {
                PredicateTruth::and(
                    truth,
                    self.evaluate_view_predicate(
                        filter.owner,
                        &filter.predicate,
                        &metadata,
                        candidate_kind,
                        candidate,
                    ),
                )
            })
    }

    pub(crate) fn evaluate_view_predicate(
        &self,
        owner: DeclarationId,
        predicate: &FilterPredicate,
        metadata: &std::collections::BTreeSet<DeclarationId>,
        candidate_kind: Option<ElementKind>,
        candidate_id: DeclarationId,
    ) -> PredicateTruth {
        match predicate {
            FilterPredicate::Boolean(value) => PredicateTruth::from(*value),
            FilterPredicate::Metadata(ordinal) => {
                let reference_id = self.filter_metadata_test(owner, *ordinal);
                match reference_id.and_then(|id| self.resolution.outcome(id)) {
                    Some(ResolutionStatus::Resolved(target)) => PredicateTruth::from(
                        metadata.contains(&target)
                            || self.standard_element_classification(target).is_some_and(
                                |general| {
                                    candidate_kind
                                        .is_some_and(|specific| specific.conforms_to(general))
                                },
                            ),
                    ),
                    Some(ResolutionStatus::Ambiguous(range)) => {
                        let mut candidates = self
                            .resolution
                            .ambiguous_candidates(range)
                            .iter()
                            .filter_map(|id| self.symbol_id(*id))
                            .collect::<Vec<_>>();
                        candidates.sort();
                        candidates.dedup();
                        PredicateTruth::Indeterminate(vec![
                            ViewSelectionObstacle::AmbiguousPredicate(
                                candidates.into_boxed_slice(),
                            ),
                        ])
                    }
                    Some(ResolutionStatus::Unsupported) => PredicateTruth::Indeterminate(vec![
                        ViewSelectionObstacle::UnsupportedPredicate,
                    ]),
                    _ => PredicateTruth::Indeterminate(vec![
                        ViewSelectionObstacle::UnresolvedPredicate,
                    ]),
                }
            }
            FilterPredicate::Not(operand) => self
                .evaluate_view_predicate(owner, operand, metadata, candidate_kind, candidate_id)
                .not(),
            FilterPredicate::And(left, right) => PredicateTruth::and(
                self.evaluate_view_predicate(owner, left, metadata, candidate_kind, candidate_id),
                self.evaluate_view_predicate(owner, right, metadata, candidate_kind, candidate_id),
            ),
            FilterPredicate::Or(left, right) => PredicateTruth::or(
                self.evaluate_view_predicate(owner, left, metadata, candidate_kind, candidate_id),
                self.evaluate_view_predicate(owner, right, metadata, candidate_kind, candidate_id),
            ),
            FilterPredicate::Compare(op, left, right) => {
                let left = self.filter_operand_value(owner, left, candidate_id);
                let right = self.filter_operand_value(owner, right, candidate_id);
                match (left, right) {
                    (Ok(left), Ok(right)) => {
                        PredicateTruth::from(filter_compare(*op, &left, &right))
                    }
                    (Err(left), Err(right)) => PredicateTruth::Indeterminate(vec![left, right]),
                    (Err(obstacle), _) | (_, Err(obstacle)) => {
                        PredicateTruth::Indeterminate(vec![obstacle])
                    }
                }
            }
            FilterPredicate::Truthy(operand) => {
                match self.filter_operand_value(owner, operand, candidate_id) {
                    Ok(value) => PredicateTruth::from(value == FilterValue::Boolean(true)),
                    Err(obstacle) => PredicateTruth::Indeterminate(vec![obstacle]),
                }
            }
            FilterPredicate::Unsupported => {
                PredicateTruth::Indeterminate(vec![ViewSelectionObstacle::UnsupportedPredicate])
            }
        }
    }

    /// The `@M` reference a filter condition of `owner` records at `ordinal`.
    fn filter_metadata_test(
        &self,
        owner: DeclarationId,
        ordinal: u32,
    ) -> Option<AuthoredReferenceId> {
        self.outgoing_reference_ids(owner)
            .iter()
            .copied()
            .find(|id| {
                self.storage.references[id.index()].kind == ReferenceKind::FilterMetadataTest
                    && self.storage.references[id.index()].ordinal == ordinal
            })
    }

    /// The exposes and filter conditions a view usage specifies, settled; see
    /// [`crate::ViewSpecification`].
    pub(crate) fn view_specification(
        &self,
        view: SymbolId,
    ) -> QueryOutcome<crate::ViewSpecification> {
        let view_id = match self.single_declaration(view) {
            Ok(id) => id,
            Err(outcome) => return outcome,
        };
        if self
            .storage
            .declaration(view_id)
            .is_none_or(|declaration| declaration.kind != crate::model::DeclarationKind::ViewUsage)
        {
            return self.query_outcome(QueryAnswer::Unsupported);
        }
        let mut exposures = Vec::new();
        for exposure in self.view_exposures(view_id) {
            let Some(exposure_symbol) = self.symbol_id(exposure) else {
                return self.query_outcome(QueryAnswer::Unsupported);
            };
            let members = self.exposure_members(exposure);
            let target = match members.target {
                ExposureTarget::Resolved(target) => match self.symbol_id(target) {
                    Some(target) => crate::ViewExposureTarget::Resolved(target),
                    None => crate::ViewExposureTarget::Unsupported,
                },
                ExposureTarget::Ambiguous(candidates) => {
                    crate::ViewExposureTarget::Ambiguous(candidates)
                }
                ExposureTarget::Unresolved => crate::ViewExposureTarget::Unresolved,
                ExposureTarget::Unsupported => crate::ViewExposureTarget::Unsupported,
            };
            let filters = self
                .expressions
                .filters_for(exposure)
                .iter()
                .filter(|filter| filter.form == FilterForm::Expose)
                .filter_map(|filter| {
                    self.view_filter_condition(filter, crate::ViewFilterSource::Expose)
                })
                .collect();
            exposures.push(crate::ViewExposure {
                exposure: exposure_symbol,
                target,
                wildcard: members.wildcard,
                recursive: members.recursive,
                members: self.symbols(members.candidates.all().into_iter()),
                filters,
            });
        }
        let filters = self
            .effective_view_filters(view_id)
            .into_iter()
            .filter_map(|(filter, source)| {
                self.view_filter_condition(
                    filter,
                    match source {
                        ViewFilterSource::Own => crate::ViewFilterSource::View,
                        ViewFilterSource::Inherited => crate::ViewFilterSource::Inherited,
                    },
                )
            })
            .collect();
        self.resolved_outcome(crate::ViewSpecification {
            view,
            exposures: exposures.into_boxed_slice(),
            filters,
        })
    }

    fn view_filter_condition(
        &self,
        filter: &crate::index::expressions::SettledFilter,
        source: crate::ViewFilterSource,
    ) -> Option<crate::ViewFilterCondition> {
        let location = document_range(&self.storage, filter.document, &filter.span)
            .ok()
            .and_then(|range| {
                Some(SourceLocation {
                    document: self.document_handle(filter.document)?,
                    range,
                    role: OccurrenceRole::Declaration,
                })
            });
        Some(crate::ViewFilterCondition {
            owner: self.symbol_id(filter.owner)?,
            source,
            location,
            predicate: self.view_filter_predicate(filter.owner, &filter.predicate),
        })
    }

    fn view_filter_predicate(
        &self,
        owner: DeclarationId,
        predicate: &FilterPredicate,
    ) -> crate::ViewFilterPredicate {
        use crate::ViewFilterPredicate as Published;
        let boxed =
            |predicate: &FilterPredicate| Box::new(self.view_filter_predicate(owner, predicate));
        match predicate {
            FilterPredicate::Boolean(value) => Published::Boolean(*value),
            FilterPredicate::Metadata(ordinal) => {
                Published::Metadata(match self.filter_metadata_test(owner, *ordinal) {
                    Some(reference) => match self.settled_filter_reference(reference) {
                        Ok(target) => self.symbol_id(target).map_or(
                            crate::ViewFilterTarget::Unsupported,
                            crate::ViewFilterTarget::Resolved,
                        ),
                        Err(obstacle) => unsettled_filter_target(obstacle),
                    },
                    None => crate::ViewFilterTarget::Unsupported,
                })
            }
            FilterPredicate::Compare(op, left, right) => Published::Compare(
                match op {
                    FilterCompareOp::Eq => crate::ViewFilterComparison::Eq,
                    FilterCompareOp::Ne => crate::ViewFilterComparison::Ne,
                    FilterCompareOp::Lt => crate::ViewFilterComparison::Lt,
                    FilterCompareOp::Le => crate::ViewFilterComparison::Le,
                    FilterCompareOp::Gt => crate::ViewFilterComparison::Gt,
                    FilterCompareOp::Ge => crate::ViewFilterComparison::Ge,
                },
                self.view_filter_operand(owner, left),
                self.view_filter_operand(owner, right),
            ),
            FilterPredicate::Truthy(operand) => {
                Published::Truthy(self.view_filter_operand(owner, operand))
            }
            FilterPredicate::Not(operand) => Published::Not(boxed(operand)),
            FilterPredicate::And(left, right) => Published::And(boxed(left), boxed(right)),
            FilterPredicate::Or(left, right) => Published::Or(boxed(left), boxed(right)),
            FilterPredicate::Unsupported => Published::Unsupported,
        }
    }

    fn view_filter_operand(
        &self,
        owner: DeclarationId,
        operand: &FilterOperand,
    ) -> crate::ViewFilterOperand {
        use crate::ViewFilterOperand as Published;
        let element = |id: DeclarationId| self.symbol_id(id);
        match self.filter_operand(owner, operand) {
            Ok(SettledFilterOperand::Value(value)) => match value {
                FilterValue::Boolean(value) => Published::Boolean(value),
                FilterValue::Integer(value) => Published::Integer(value),
                FilterValue::Real(value) => Published::Real(value),
                FilterValue::String(value) => Published::String(value),
                FilterValue::Element(target) => element(target).map_or(
                    Published::Unsettled(crate::ViewFilterTarget::Unsupported),
                    Published::Element,
                ),
                FilterValue::Absent => Published::Unsettled(crate::ViewFilterTarget::Unsupported),
            },
            Ok(SettledFilterOperand::MetadataFeature { metadata, feature }) => {
                match (element(metadata), element(feature)) {
                    (Some(metadata), Some(feature)) => {
                        Published::MetadataFeature { metadata, feature }
                    }
                    _ => Published::Unsettled(crate::ViewFilterTarget::Unsupported),
                }
            }
            Err(obstacle) => Published::Unsettled(unsettled_filter_target(obstacle)),
        }
    }

    /// What a filter operand denotes, independent of any candidate.
    ///
    /// A name settles through the one reference the filter lowering recorded for it on `owner`.
    /// When that names a feature of a metadata definition (`Safety::isMandatory`), or the member
    /// access is rooted at a cast to one (`(as Safety).isMandatory`), the operand reads that
    /// feature on the candidate's metadata (KerML 7.4.14); otherwise it stands for the element
    /// it names (`StatusKind::tbc`).
    pub(crate) fn filter_operand(
        &self,
        owner: DeclarationId,
        operand: &FilterOperand,
    ) -> Result<SettledFilterOperand, ViewSelectionObstacle> {
        let (kind, span) = match operand {
            FilterOperand::Boolean(value) => {
                return Ok(SettledFilterOperand::Value(FilterValue::Boolean(*value)))
            }
            FilterOperand::Integer(value) => {
                return Ok(SettledFilterOperand::Value(FilterValue::Integer(*value)))
            }
            FilterOperand::Real(value) => {
                return Ok(SettledFilterOperand::Value(FilterValue::Real(*value)))
            }
            FilterOperand::String(value) => {
                return Ok(SettledFilterOperand::Value(FilterValue::String(
                    value.clone(),
                )))
            }
            FilterOperand::Reference(kind, span) => (*kind, *span),
        };
        let Some(reference_id) = self
            .outgoing_reference_ids(owner)
            .iter()
            .copied()
            .find(|id| {
                self.storage
                    .references
                    .get(id.index())
                    .is_some_and(|reference| reference.kind == kind && reference.span == span)
            })
        else {
            // The lowering reported this shape as unsupported and recorded no reference.
            return Err(ViewSelectionObstacle::UnsupportedPredicate);
        };
        let target = self.settled_filter_reference(reference_id)?;
        let cast = crate::resolve::root_narrowing(&self.storage.references[reference_id.index()])
            .and_then(|narrowing| match narrowing.target {
                crate::lower::facts::MemberAccessTarget::Reference(cast) => Some(cast),
                crate::lower::facts::MemberAccessTarget::ExpressionResult(_) => None,
            });
        let metadata = match cast {
            Some(cast) => Some(self.settled_filter_reference(cast)?),
            None => self
                .storage
                .declaration(target)
                .and_then(|declaration| declaration.owner),
        }
        .filter(|definition| self.is_metadata_definition(*definition));
        Ok(match metadata {
            Some(metadata) => SettledFilterOperand::MetadataFeature {
                metadata,
                feature: target,
            },
            None => SettledFilterOperand::Value(FilterValue::Element(target)),
        })
    }

    fn settled_filter_reference(
        &self,
        reference: AuthoredReferenceId,
    ) -> Result<DeclarationId, ViewSelectionObstacle> {
        match self.resolution.outcome(reference) {
            Some(ResolutionStatus::Resolved(target)) => Ok(target),
            Some(ResolutionStatus::Ambiguous(range)) => {
                let mut candidates = self
                    .resolution
                    .ambiguous_candidates(range)
                    .iter()
                    .filter_map(|id| self.symbol_id(*id))
                    .collect::<Vec<_>>();
                candidates.sort();
                candidates.dedup();
                Err(ViewSelectionObstacle::AmbiguousPredicate(
                    candidates.into_boxed_slice(),
                ))
            }
            Some(ResolutionStatus::Unsupported) => Err(ViewSelectionObstacle::UnsupportedPredicate),
            _ => Err(ViewSelectionObstacle::UnresolvedPredicate),
        }
    }

    /// Whether an operand can read a feature of `declaration`: it is a metadata definition, or a
    /// metaclass of the abstract syntax, which KerML declares as one (`KerML::Feature`).
    fn is_metadata_definition(&self, declaration: DeclarationId) -> bool {
        self.symbol_entry(declaration)
            .is_some_and(|entry| entry.kind == ElementKind::MetadataDefinition)
            || self.abstract_syntax_metaclass(declaration).is_some()
    }

    /// The abstract syntax metaclass `definition` reflects, if it is one of `KerML` or `SysML`.
    fn abstract_syntax_metaclass(
        &self,
        definition: DeclarationId,
    ) -> Option<AbstractSyntaxMetaclass> {
        if let Some(kind) = self.standard_element_classification(definition) {
            return Some(AbstractSyntaxMetaclass::Kind(kind));
        }
        let entry = self.symbol_entry(definition)?;
        let reflective = self.is_standard_library(definition)
            && (entry.kind == ElementKind::Metaclass
                || (entry.kind == ElementKind::MetadataDefinition
                    && self
                        .qualified_name(definition)
                        .starts_with("SysML::Systems::")));
        if !reflective {
            return None;
        }
        Some(match entry.name.as_deref() {
            Some("Element") => AbstractSyntaxMetaclass::Element,
            _ => AbstractSyntaxMetaclass::Unpublished,
        })
    }

    /// The value of an abstract syntax attribute (`isReference`) for one candidate.
    ///
    /// SysML 7.5.4: "abstract syntax metadata for the element can be tested as if the element had
    /// an implicit metadata usage defined by the definition from the SysML package corresponding
    /// to the abstract syntax metaclass of the element". Each value is the settled fact this
    /// model already owns for the declaration. A property it does not publish (`ownedPart`) is an
    /// unsupported predicate input, never an absent value.
    fn abstract_syntax_value(
        &self,
        candidate: DeclarationId,
        feature: DeclarationId,
    ) -> Result<FilterValue, ViewSelectionObstacle> {
        let unsupported = || ViewSelectionObstacle::UnsupportedPredicate;
        let declaration = self
            .storage
            .declaration(candidate)
            .ok_or_else(unsupported)?;
        let facts = self
            .storage
            .declaration_facts(candidate)
            .ok_or_else(unsupported)?;
        let modifiers = &facts.modifiers;
        let text = |name: Option<&str>| {
            Ok(name.map_or(FilterValue::Absent, |name| FilterValue::String(name.into())))
        };
        let value = match self.authored_name(feature).ok_or_else(unsupported)? {
            "isReference" => self
                .types
                .usage_is_reference(&self.storage, candidate)
                .ok_or_else(unsupported)?,
            "isComposite" => self.usage_is_composite(candidate),
            "isAbstract" => modifiers.effectively_abstract(declaration.kind),
            "isVariation" => modifiers.effectively_variation(declaration.kind),
            "isIndividual" => modifiers.individual,
            "isDerived" => modifiers.derived,
            "isEnd" => modifiers.end,
            "isConstant" => modifiers.constant,
            "isOrdered" => modifiers.ordered,
            "isUnique" => !modifiers.nonunique,
            "isParallel" => modifiers.parallel,
            "isPortion" => modifiers.portion || facts.portion_kind.is_some(),
            "declaredName" => return text(self.authored_name(candidate)),
            "name" => return text(self.effective_name(candidate)),
            "declaredShortName" => {
                return text(
                    facts
                        .short_name
                        .resolved()
                        .and_then(|name| self.storage.symbol(name)),
                )
            }
            _ => return Err(unsupported()),
        };
        Ok(FilterValue::Boolean(value))
    }

    /// The value a filter operand has for one candidate.
    ///
    /// A feature of a metaclass (`(as SysML::PartUsage).isReference`) is read on the candidate
    /// itself ([`Self::abstract_syntax_value`]), and has no value on an element of another
    /// metaclass. Any other metadata feature is read on the candidate's first annotation whose
    /// definition is, or specializes, the operand's metadata definition: the value of the
    /// annotation feature that redefines it, else the definition's own default. A candidate
    /// without such an annotation has no value ([`FilterValue::Absent`], the empty sequence a cast
    /// of it yields).
    fn filter_operand_value(
        &self,
        owner: DeclarationId,
        operand: &FilterOperand,
        candidate: DeclarationId,
    ) -> Result<FilterValue, ViewSelectionObstacle> {
        let (metadata, feature) = match self.filter_operand(owner, operand)? {
            SettledFilterOperand::Value(value) => return Ok(value),
            SettledFilterOperand::MetadataFeature { metadata, feature } => (metadata, feature),
        };
        if let Some(metaclass) = self.abstract_syntax_metaclass(metadata) {
            let applies = match metaclass {
                AbstractSyntaxMetaclass::Element => true,
                AbstractSyntaxMetaclass::Kind(general) => self
                    .storage
                    .declaration(candidate)
                    .is_some_and(|declaration| {
                        crate::model::element_kind::element_kind(declaration.kind)
                            .conforms_to(general)
                    }),
                AbstractSyntaxMetaclass::Unpublished => {
                    return Err(ViewSelectionObstacle::UnsupportedPredicate)
                }
            };
            return if applies {
                self.abstract_syntax_value(candidate, feature)
            } else {
                Ok(FilterValue::Absent)
            };
        }
        let Some((annotation, _)) = self
            .bound_metadata_annotations(candidate, AnnotationScope::Owned)
            .into_iter()
            .find(|(_, definition)| {
                definition.is_some_and(|found| {
                    found == metadata
                        || self
                            .types
                            .supertypes(found)
                            .iter()
                            .any(|(general, _)| *general == metadata)
                })
            })
        else {
            return Ok(FilterValue::Absent);
        };
        let redefining = self
            .child_declarations(annotation.annotation)
            .iter()
            .copied()
            .find(|child| {
                self.outgoing_reference_ids(*child).iter().any(|id| {
                    self.storage
                        .references
                        .get(id.index())
                        .is_some_and(|reference| reference.kind == ReferenceKind::Redefinition)
                        && matches!(
                            self.resolution.outcome(*id),
                            Some(ResolutionStatus::Resolved(found)) if found == feature
                        )
                })
            });
        if let Some(value) = redefining.map(|child| self.filter_feature_value(child)) {
            match value {
                Ok(FilterValue::Absent) => {}
                settled => return settled,
            }
        }
        self.filter_feature_value(feature)
    }

    /// The bound value of a feature as a filter value: a scalar its evaluation fact settled, or
    /// the element a bare reference value names (`status = StatusKind::tbc`). A feature without
    /// a value is [`FilterValue::Absent`]; any other value is an unsupported predicate input.
    fn filter_feature_value(
        &self,
        feature: DeclarationId,
    ) -> Result<FilterValue, ViewSelectionObstacle> {
        if let Some(fact) = self.evaluation_fact(feature) {
            if let EvaluationState::Literal(scalar) | EvaluationState::Evaluated(scalar) =
                &fact.state
            {
                return match scalar {
                    EvaluatedScalar::Boolean(value) => Ok(FilterValue::Boolean(*value)),
                    EvaluatedScalar::Integer(value) => Ok(FilterValue::Integer(*value)),
                    EvaluatedScalar::Real(value) => Ok(FilterValue::Real(*value)),
                    EvaluatedScalar::String(value) => Ok(FilterValue::String(value.clone())),
                    EvaluatedScalar::Quantity { .. } => {
                        Err(ViewSelectionObstacle::UnsupportedPredicate)
                    }
                };
            }
        }
        let Some(record) = self
            .storage
            .feature_values
            .iter()
            .find(|record| record.declaration == feature)
        else {
            return Ok(FilterValue::Absent);
        };
        let plain_reference = self
            .storage
            .feature_reference_expressions
            .iter()
            .any(|expression| expression.expression == record.value);
        match self.outgoing_reference_ids(record.value) {
            [reference] if plain_reference => self
                .settled_filter_reference(*reference)
                .map(FilterValue::Element),
            _ => Err(ViewSelectionObstacle::UnsupportedPredicate),
        }
    }

    /// Maps the standard SysML classification metadata to the element-kind vocabulary owned by
    /// this semantic model. The library declares these classifiers as metadata definitions (rather
    /// than KerML `metaclass` declarations), so ordinary metadata-annotation lookup alone cannot
    /// answer `@SysML::PartUsage`. Restricting the mapping to admitted standard-library sources
    /// prevents a workspace declaration with the same short name from impersonating the contract.
    pub(crate) fn standard_element_classification(
        &self,
        target: DeclarationId,
    ) -> Option<ElementKind> {
        let declaration = self.storage.declaration(target)?;
        if self.storage.documents[declaration.document.index()].role
            != source_identity::SourceRole::StandardLibrary
        {
            return None;
        }
        let entry = self.symbol_entry(target)?;
        let standard_sysml_metadata = entry.kind == ElementKind::MetadataDefinition
            && self.qualified_name(target).starts_with("SysML::Systems::");
        if !standard_sysml_metadata && entry.kind != ElementKind::Metaclass {
            return None;
        }
        entry.name.as_deref().and_then(ElementKind::parse)
    }

    pub(crate) fn element_details(&self, symbol: SymbolId) -> QueryOutcome<ElementDetails> {
        if self
            .metadata
            .completeness
            .contains(crate::PublicationObstacle::NonConverged)
        {
            return self.query_outcome(QueryAnswer::Incomplete);
        }
        let Some(id) = self.declaration_of(symbol) else {
            return self.query_outcome(QueryAnswer::Unresolved);
        };
        match self.details(id) {
            Some(details) => self.resolved_outcome(details),
            None => self.query_outcome(QueryAnswer::Unresolved),
        }
    }

    pub(crate) fn element_details_at(
        &self,
        document: &str,
        position: TextPosition,
    ) -> QueryOutcome<ElementDetailsAt> {
        let Some(document_id) = self.documents.document(&self.storage, document) else {
            return self.query_outcome(QueryAnswer::Unresolved);
        };
        let Some(positions) = self.documents.positions(document_id) else {
            return self.query_outcome(QueryAnswer::Unresolved);
        };

        let containing = positions
            .spans
            .innermost_containing(position)
            .and_then(|id| self.details(id));

        let reference_id = leaf_ranges_containing(&positions.references, position).next();
        let reference_kind = reference_id.map(|reference_id| {
            crate::model::render::reference_kind(self.storage.references[reference_id.index()].kind)
        });
        let referenced = reference_id.map_or(ReferencedDetails::None, |reference_id| {
            match self.resolution.outcome(reference_id) {
                Some(ResolutionStatus::Resolved(target)) => self
                    .details(target)
                    .map_or(ReferencedDetails::Unresolved, |details| {
                        ReferencedDetails::Resolved(Box::new(details))
                    }),
                Some(ResolutionStatus::Ambiguous(candidates)) => ReferencedDetails::Ambiguous(
                    self.resolution
                        .ambiguous_candidates(candidates)
                        .iter()
                        .filter_map(|candidate| self.details(*candidate))
                        .collect(),
                ),
                Some(ResolutionStatus::Unsupported) => ReferencedDetails::Unsupported,
                Some(ResolutionStatus::NonConverged) => ReferencedDetails::Incomplete,
                Some(ResolutionStatus::Unresolved) | None => ReferencedDetails::Unresolved,
            }
        });

        self.resolved_outcome(ElementDetailsAt {
            containing,
            reference_kind,
            referenced,
        })
    }

    pub(crate) fn details(&self, id: DeclarationId) -> Option<ElementDetails> {
        let inspection = self.inspection(id)?;
        let declaration = self.storage.declaration(id)?;
        let typing = self.family(id, Family::Typing);
        let specialization = self.family(id, Family::Specialization);
        let subsetting = self.family(id, Family::Subsetting);
        let redefinition = self.family(id, Family::Redefinition);
        let effective_typing = self.effective_typing(id, &typing, &subsetting, &redefinition);
        let evaluation = self.element_evaluation(id)?;
        Some(ElementDetails {
            owner: declaration.owner.and_then(|owner| self.symbol_entry(owner)),
            analysis: self.analysis_evaluation(id, &evaluation.state),
            evaluation,
            inherited_features: self.inherited_features(id),
            metadata: self.metadata_annotations(id),
            incoming: self.incoming_relationships(id),
            outgoing: self.outgoing_relationships(id),
            typing,
            effective_typing,
            specialization,
            subsetting,
            redefinition,
            inspection,
            conjugated: self.typing_is_conjugated(id),
        })
    }

    /// `port p : ~T` carries the conjugation on the feature-typing reference. The resolved target
    /// is still `T`.
    fn typing_is_conjugated(&self, id: DeclarationId) -> bool {
        self.outgoing_reference_ids(id).iter().any(|reference_id| {
            let reference = &self.storage.references[reference_id.index()];
            reference.kind == ReferenceKind::FeatureTyping && reference.flags.conjugated
        })
    }

    /// The authored references of one family, reduced to a single closed outcome.
    ///
    /// Implied references are excluded: this answers *what the author declared*, and a resolver-
    /// synthesized redefinition would otherwise make every usage report a redefinition nobody
    /// wrote. The implied ones remain visible through
    /// [`crate::details::ElementDetails::outgoing`], with their provenance intact.
    pub(crate) fn family(&self, id: DeclarationId, family: Family) -> RelationshipFamily {
        let mut targets = Vec::new();
        let mut candidates = Vec::new();
        let mut authored = 0usize;
        let mut resolved = 0usize;
        let mut ambiguous = false;
        let mut unsupported = false;

        for reference_id in self.outgoing_reference_ids(id) {
            let reference = &self.storage.references[reference_id.index()];
            if reference.flags.implied || !family.accepts(reference.kind) {
                continue;
            }
            authored += 1;
            match self.reference_outcome(*reference_id) {
                ReferenceOutcome::Resolved(target) => {
                    resolved += 1;
                    targets.push(target);
                }
                ReferenceOutcome::Ambiguous(found) => {
                    ambiguous = true;
                    candidates.extend(found);
                }
                ReferenceOutcome::Unsupported => unsupported = true,
                ReferenceOutcome::Unresolved => {}
            }
        }

        let outcome = if authored == 0 {
            RelationshipOutcome::NotApplicable
        } else if ambiguous {
            RelationshipOutcome::Ambiguous
        } else if unsupported {
            RelationshipOutcome::Unsupported
        } else if resolved == authored {
            RelationshipOutcome::Resolved
        } else if resolved == 0 {
            RelationshipOutcome::Unresolved
        } else {
            RelationshipOutcome::Partial
        };
        RelationshipFamily {
            outcome,
            targets: self.entries(targets),
            candidates: self.entries(candidates),
        }
    }

    /// The types the element has once inherited typing is taken into account.
    ///
    /// The outcome is a fact about the declaration rather than about the list. When the type index
    /// settled nothing, the answer is the least settled of the declared typing and the feature
    /// specializations it would have inherited along -- so "declares nothing" and "declared a
    /// typing that did not resolve" stay apart.
    pub(crate) fn effective_typing(
        &self,
        id: DeclarationId,
        typing: &RelationshipFamily,
        subsetting: &RelationshipFamily,
        redefinition: &RelationshipFamily,
    ) -> EffectiveTyping {
        // Types reached through something the element authored: the direct types of each authored
        // subsetting or redefinition target, and those targets' own authored-inherited types.
        // Implied library types of the general (`Part` via `Parts::parts`) stay out, so
        // `part engine :>> vehicle.powerplant` keeps the powerplant's authored type without
        // re-labeling the kernel chain as authored. Provenance is decided here, not re-derived
        // by each consumer.
        let authored_inherited = self.authored_inherited_types(subsetting, redefinition);

        let mut types = self
            .types
            .effective_types(id)
            .iter()
            .filter_map(|(target, source)| {
                let (origin, provenance) = match source {
                    types::EffectiveTypeSource::Direct => (
                        EffectiveTypeOrigin::Direct,
                        RelationshipProvenance::Authored,
                    ),
                    types::EffectiveTypeSource::Inherited(from) => (
                        EffectiveTypeOrigin::Inherited(self.symbol_id(*from)?),
                        if authored_inherited.contains(target) {
                            RelationshipProvenance::Authored
                        } else {
                            RelationshipProvenance::Implied
                        },
                    ),
                };
                Some(EffectiveTypeEntry {
                    element: self.symbol_entry(*target)?,
                    origin,
                    provenance,
                })
            })
            .collect::<Vec<_>>();
        types.sort_by_key(|left| left.element.identity);
        types.dedup_by(|left, right| left.element.identity == right.element.identity);

        let mut candidates = typing
            .candidates
            .iter()
            .cloned()
            .map(|element| EffectiveTypeEntry {
                element,
                origin: EffectiveTypeOrigin::Direct,
                provenance: RelationshipProvenance::Authored,
            })
            .collect::<Vec<_>>();
        // An ambiguous subsetting or redefinition names candidate *features*, not candidate
        // types. Keep only the candidate's authored types (direct, then along its authored
        // generals) so an ambiguous `:>>` does not promote the kernel chain.
        for feature in subsetting
            .candidates
            .iter()
            .chain(redefinition.candidates.iter())
        {
            let Ok(feature_id) = self.single_declaration::<()>(feature.identity) else {
                continue;
            };
            for type_id in self.authored_types_of(feature_id) {
                let Some(element) = self.symbol_entry(type_id) else {
                    continue;
                };
                candidates.push(EffectiveTypeEntry {
                    element,
                    origin: EffectiveTypeOrigin::Inherited(feature.identity),
                    provenance: RelationshipProvenance::Authored,
                });
            }
        }
        candidates.sort_by_key(|left| left.element.identity);
        candidates.dedup_by(|left, right| left.element.identity == right.element.identity);

        let contributors = [typing.outcome, subsetting.outcome, redefinition.outcome];
        let applicable = contributors
            .into_iter()
            .filter(|outcome| *outcome != RelationshipOutcome::NotApplicable)
            .collect::<Vec<_>>();
        let outcome = if applicable.is_empty() {
            RelationshipOutcome::NotApplicable
        } else if applicable.contains(&RelationshipOutcome::Ambiguous) {
            RelationshipOutcome::Ambiguous
        } else if applicable.contains(&RelationshipOutcome::Unsupported) {
            RelationshipOutcome::Unsupported
        } else if !types.is_empty()
            && applicable
                .iter()
                .all(|outcome| *outcome == RelationshipOutcome::Resolved)
        {
            RelationshipOutcome::Resolved
        } else if !types.is_empty() {
            RelationshipOutcome::Partial
        } else if applicable
            .iter()
            .all(|outcome| *outcome == RelationshipOutcome::Unresolved)
        {
            RelationshipOutcome::Unresolved
        } else {
            // At least one path settled, but it did not publish a type. This is an incomplete
            // effective result, never evidence that the element is untyped.
            RelationshipOutcome::Partial
        };
        EffectiveTyping {
            outcome,
            types: types.into_boxed_slice(),
            candidates: candidates.into_boxed_slice(),
        }
    }

    /// Direct types of each authored subsetting/redefinition general, plus those generals'
    /// authored-inherited types. Implied library types of a general are not included.
    fn authored_inherited_types(
        &self,
        subsetting: &RelationshipFamily,
        redefinition: &RelationshipFamily,
    ) -> std::collections::BTreeSet<DeclarationId> {
        let mut collected = std::collections::BTreeSet::new();
        let mut visiting = std::collections::BTreeSet::new();
        for target in subsetting.targets.iter().chain(redefinition.targets.iter()) {
            let Ok(target_id) = self.single_declaration::<()>(target.identity) else {
                continue;
            };
            self.collect_authored_types_of(target_id, &mut collected, &mut visiting);
        }
        collected
    }

    /// Direct types of `feature` and types reached through its authored generals.
    fn authored_types_of(
        &self,
        feature: DeclarationId,
    ) -> std::collections::BTreeSet<DeclarationId> {
        let mut collected = std::collections::BTreeSet::new();
        let mut visiting = std::collections::BTreeSet::new();
        self.collect_authored_types_of(feature, &mut collected, &mut visiting);
        collected
    }

    fn collect_authored_types_of(
        &self,
        feature: DeclarationId,
        collected: &mut std::collections::BTreeSet<DeclarationId>,
        visiting: &mut std::collections::BTreeSet<DeclarationId>,
    ) {
        if !visiting.insert(feature) {
            return;
        }
        for (type_id, source) in self.types.effective_types(feature) {
            if *source == types::EffectiveTypeSource::Direct {
                collected.insert(*type_id);
            }
        }
        let subsetting = self.family(feature, Family::Subsetting);
        let redefinition = self.family(feature, Family::Redefinition);
        for target in subsetting.targets.iter().chain(redefinition.targets.iter()) {
            let Ok(target_id) = self.single_declaration::<()>(target.identity) else {
                continue;
            };
            self.collect_authored_types_of(target_id, collected, visiting);
        }
    }

    /// Features the element has without declaring them, with the type that declares each.
    ///
    /// Starts from what the element is typed by and what it directly specializes, then walks the
    /// specialization edges of each owner. A name the element declares itself, or that a nearer
    /// owner already contributed, shadows the further one -- so a redefinition suppresses the
    /// feature it redefines rather than listing both.
    pub(crate) fn inherited_features(&self, id: DeclarationId) -> Box<[InheritedFeature]> {
        let mut queue = std::collections::VecDeque::new();
        let mut seed = self
            .types
            .direct_types(id)
            .iter()
            .map(|(target, _)| *target)
            .chain(
                self.types
                    .supertypes(id)
                    .iter()
                    .filter(|(_, scopes)| {
                        types::scopes_of(*scopes)
                            .any(|scope| scope == types::ScopeBits::Subclassification)
                    })
                    .map(|(target, _)| *target),
            )
            .collect::<Vec<_>>();
        seed.sort_by_key(|target| self.symbol_id(*target));
        seed.dedup();
        let direct_owners = seed
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        queue.extend(seed);
        let eligible = self
            .inherited_feature_members(id)
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();

        // Membership eligibility above already excludes redefined targets by identity.
        // Retain the inspector's nearest-first presentation and same-name shadowing.
        let mut shadowed = std::collections::BTreeSet::new();
        for child in self.child_declarations(id) {
            if let Some(name) = self.declaration_name(*child) {
                shadowed.insert(name);
            }
        }
        let mut visited = std::collections::BTreeSet::new();
        let mut inherited = Vec::new();
        while let Some(owner) = queue.pop_front() {
            if !visited.insert(owner) {
                continue;
            }
            let Some(declared_in) = self.symbol_entry(owner) else {
                continue;
            };
            for child in self.child_declarations(owner) {
                if !eligible.contains(child) || self.types.featuring_type(*child) != Some(owner) {
                    continue;
                }
                let Some(name) = self.declaration_name(*child) else {
                    continue;
                };
                if !shadowed.insert(name) {
                    continue;
                }
                let Some(feature) = self.symbol_entry(*child) else {
                    continue;
                };
                inherited.push(InheritedFeature {
                    feature,
                    declared_in: declared_in.clone(),
                    is_direct: direct_owners.contains(&owner),
                });
            }
            let mut bases = self
                .types
                .supertypes(owner)
                .iter()
                .filter(|(_, scopes)| {
                    types::scopes_of(*scopes)
                        .any(|scope| scope == types::ScopeBits::Subclassification)
                })
                .map(|(target, _)| *target)
                .collect::<Vec<_>>();
            bases.sort_by_key(|target| self.symbol_id(*target));
            queue.extend(bases);
        }
        inherited.into_boxed_slice()
    }

    fn metadata_annotation_targets(
        &self,
        annotated_element: DeclarationId,
    ) -> std::collections::BTreeSet<DeclarationId> {
        self.bound_metadata_annotations(annotated_element, AnnotationScope::Annotated)
            .into_iter()
            .filter_map(|(_, definition)| definition)
            .collect()
    }

    /// The metadata definitions a filter condition can test on `candidate`.
    ///
    /// Package::includeAsMember (KerML 8.3.4.13) and ViewUsage::includeAsExposed
    /// (SysML 2.0 8.3.26.11) read `element.ownedAnnotation.annotatingElement`: only metadata
    /// the element owns counts, so `@M about X;` written outside `X` is not seen by a filter.
    fn filter_metadata_targets(
        &self,
        candidate: DeclarationId,
    ) -> std::collections::BTreeSet<DeclarationId> {
        self.bound_metadata_annotations(candidate, AnnotationScope::Owned)
            .into_iter()
            .filter_map(|(_, definition)| definition)
            .collect()
    }

    /// The metadata annotations that annotate `element`, each with its settled definition.
    ///
    /// KerML 8.3.2.3 Annotation: an `about` clause names the annotated elements, so
    /// `@Open about Tracked;` annotates `Tracked`, not the namespace that owns the usage; the
    /// binding is the canonical `metadata_annotation_binds_to`. The definition is the
    /// annotation's `MetadataAnnotation` reference, or the FeatureTyping of a
    /// `metadata m : Tag;` usage (`metadata_annotation_definition_kind`).
    fn bound_metadata_annotations(
        &self,
        element: DeclarationId,
        scope: AnnotationScope,
    ) -> Vec<(
        &crate::lower::facts::MetadataAnnotationRecord,
        Option<DeclarationId>,
    )> {
        self.storage
            .metadata_annotations
            .iter()
            .filter(|record| {
                let about = self.metadata_annotation_about_references(record.annotation);
                match scope {
                    AnnotationScope::Annotated => {
                        self.metadata_annotation_binds_to(record, &about, element)
                    }
                    // An owned annotation: a `#M` prefix or an annotating member of the
                    // element's body without an `about` clause. The KerML annotations overview
                    // treats the owning namespace of such a member as its annotated element, and
                    // the KerML packages clause filters on body metadata
                    // (`struct System { @ApprovalAnnotation {...} }`).
                    AnnotationScope::Owned => {
                        about.is_empty() && record.annotated_element == element
                    }
                }
            })
            .map(|record| {
                let definition_kind = Self::metadata_annotation_definition_kind(record.form);
                let definition = self
                    .outgoing_reference_ids(record.annotation)
                    .iter()
                    .find(|reference_id| {
                        self.storage
                            .references
                            .get(reference_id.index())
                            .is_some_and(|reference| reference.kind == definition_kind)
                    })
                    .and_then(
                        |reference_id| match self.resolution.outcome(*reference_id) {
                            Some(ResolutionStatus::Resolved(target)) => Some(target),
                            _ => None,
                        },
                    );
                (record, definition)
            })
            .collect()
    }

    /// The metadata definitions annotating this element, in canonical order.
    ///
    /// Each authored annotation has its own MetadataUsage identity. The lowering record supplies
    /// the annotated endpoint and that usage's reference supplies the settled metadata type; this
    /// projection never infers either endpoint from a name or presentation relationship.
    pub(crate) fn metadata_annotations(&self, id: DeclarationId) -> Box<[SymbolEntry]> {
        self.entries(self.metadata_annotation_targets(id).into_iter().collect())
    }

    pub(crate) fn incoming_relationships(&self, id: DeclarationId) -> Box<[ConnectedElement]> {
        let mut connected = Vec::new();
        for reference_id in self.reverse_references.references(id) {
            let reference = &self.storage.references[reference_id.index()];
            let Some(kind) = writer::relationship_kind(reference.kind) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(reference.source) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: if reference.flags.implied {
                    RelationshipProvenance::Implied
                } else {
                    RelationshipProvenance::Authored
                },
                peer,
                location: self.reference_location(reference),
            });
        }
        for index in self.incoming_implied_indices(id) {
            let implied = &self.resolution.implied_relationships[*index as usize];
            let Some(kind) = writer::relationship_kind(implied.kind) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(implied.source) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: RelationshipProvenance::Implied,
                peer,
                location: None,
            });
        }
        for index in self.incoming_authored_relationship_indices(id) {
            let relationship = &self.resolution.authored_relationships[*index as usize];
            let Some(kind) = writer::relationship_kind(relationship.kind) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(relationship.source) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: RelationshipProvenance::Authored,
                peer,
                location: self
                    .storage
                    .references
                    .get(relationship.declaration.index())
                    .and_then(|reference| self.reference_location(reference)),
            });
        }
        canonicalize(connected)
    }

    pub(crate) fn outgoing_relationships(&self, id: DeclarationId) -> Box<[ConnectedElement]> {
        let mut connected = Vec::new();
        for reference_id in self.outgoing_reference_ids(id) {
            let reference = &self.storage.references[reference_id.index()];
            let Some(kind) = writer::relationship_kind(reference.kind) else {
                continue;
            };
            let ReferenceOutcome::Resolved(target) = self.reference_outcome(*reference_id) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(target) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: if reference.flags.implied {
                    RelationshipProvenance::Implied
                } else {
                    RelationshipProvenance::Authored
                },
                peer,
                location: self.reference_location(reference),
            });
        }
        for index in self.outgoing_implied_indices(id) {
            let implied = &self.resolution.implied_relationships[*index as usize];
            let Some(kind) = writer::relationship_kind(implied.kind) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(implied.target) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: RelationshipProvenance::Implied,
                peer,
                location: None,
            });
        }
        for index in self.outgoing_authored_relationship_indices(id) {
            let relationship = &self.resolution.authored_relationships[*index as usize];
            let Some(kind) = writer::relationship_kind(relationship.kind) else {
                continue;
            };
            let Some(peer) = self.symbol_entry(relationship.target) else {
                continue;
            };
            connected.push(ConnectedElement {
                kind,
                provenance: RelationshipProvenance::Authored,
                peer,
                location: self
                    .storage
                    .references
                    .get(relationship.declaration.index())
                    .and_then(|reference| self.reference_location(reference)),
            });
        }
        canonicalize(connected)
    }

    /// The verdict channel of one element, read from the same settled state its value channel
    /// publishes, so the two can never disagree.
    pub(crate) fn analysis_evaluation(
        &self,
        id: DeclarationId,
        state: &EvaluationState,
    ) -> AnalysisEvaluation {
        let kind = self
            .storage
            .declaration(id)
            .map(|declaration| element_kind::element_kind(declaration.kind));
        if !kind.is_some_and(is_verdict_bearing) {
            return AnalysisEvaluation::NotApplicable;
        }
        match state {
            EvaluationState::NotApplicable => AnalysisEvaluation::NotApplicable,
            EvaluationState::NotRun => AnalysisEvaluation::NotRun,
            EvaluationState::Literal(value) | EvaluationState::Evaluated(value) => match value {
                EvaluatedScalar::Boolean(passed) => AnalysisEvaluation::Verdict(*passed),
                other => AnalysisEvaluation::Computed(other.clone()),
            },
            other => AnalysisEvaluation::Unsettled(other.clone()),
        }
    }

    pub(crate) fn reference_outcome(&self, reference_id: AuthoredReferenceId) -> ReferenceOutcome {
        match self.resolution.outcome(reference_id) {
            Some(ResolutionStatus::Resolved(target)) => ReferenceOutcome::Resolved(target),
            Some(ResolutionStatus::Ambiguous(candidates)) => ReferenceOutcome::Ambiguous(
                self.resolution.ambiguous_candidates(candidates).to_vec(),
            ),
            Some(ResolutionStatus::Unsupported) => ReferenceOutcome::Unsupported,
            Some(ResolutionStatus::Unresolved) | Some(ResolutionStatus::NonConverged) | None => {
                ReferenceOutcome::Unresolved
            }
        }
    }

    pub(crate) fn reference_location(
        &self,
        reference: &AuthoredReference,
    ) -> Option<SourceLocation> {
        let source = self.storage.declaration(reference.source)?;
        let document = self.document_handle(source.document)?;
        let range = document_range(&self.storage, source.document, &reference.span).ok()?;
        Some(SourceLocation {
            document,
            range,
            role: OccurrenceRole::Reference,
        })
    }

    pub(crate) fn declaration_name(&self, id: DeclarationId) -> Option<Box<str>> {
        self.storage
            .declaration(id)
            .and_then(|declaration| declaration.name.resolved())
            .and_then(|name| self.storage.symbol(name))
            .filter(|name| !name.trim().is_empty())
            .map(Into::into)
    }

    /// Distinct symbol entries in canonical identity order.
    pub(crate) fn entries(&self, declarations: Vec<DeclarationId>) -> Box<[SymbolEntry]> {
        let mut entries = declarations
            .into_iter()
            .filter_map(|id| self.symbol_entry(id))
            .collect::<Vec<_>>();
        entries.sort_by_key(|left| left.identity);
        entries.dedup_by(|left, right| left.identity == right.identity);
        entries.into_boxed_slice()
    }
}

/// One canonical order for a relationship list, independent of the order the tables were built in.
pub(crate) fn canonicalize(mut connected: Vec<ConnectedElement>) -> Box<[ConnectedElement]> {
    connected.sort_by(|left, right| {
        left.kind
            .cmp(right.kind)
            .then_with(|| left.peer.identity.cmp(&right.peer.identity))
            .then_with(|| left.provenance.cmp(&right.provenance))
    });
    connected.dedup_by(|left, right| {
        left.kind == right.kind
            && left.peer.identity == right.peer.identity
            && left.provenance == right.provenance
    });
    connected.into_boxed_slice()
}

fn unsettled_filter_target(obstacle: ViewSelectionObstacle) -> crate::ViewFilterTarget {
    match obstacle {
        ViewSelectionObstacle::UnresolvedPredicate => crate::ViewFilterTarget::Unresolved,
        ViewSelectionObstacle::AmbiguousPredicate(candidates) => {
            crate::ViewFilterTarget::Ambiguous(candidates)
        }
        ViewSelectionObstacle::UnsupportedPredicate => crate::ViewFilterTarget::Unsupported,
    }
}

/// Where an effective view filter condition is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewFilterSource {
    /// In the view's own body.
    Own,
    /// In a view definition or view the view specializes.
    Inherited,
}

/// A metaclass of the KerML or SysML abstract syntax, as a filter condition names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AbstractSyntaxMetaclass {
    /// `KerML::Element`, which every element is.
    Element,
    Kind(ElementKind),
    /// A metaclass this model publishes no element of.
    Unpublished,
}

/// A filter operand settled independently of any candidate.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SettledFilterOperand {
    Value(FilterValue),
    /// A feature of `metadata`, read on each candidate's annotation of it.
    MetadataFeature {
        metadata: DeclarationId,
        feature: DeclarationId,
    },
}

/// The value of a view-filter operand for one candidate.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FilterValue {
    Boolean(bool),
    Integer(i64),
    Real(f64),
    String(Box<str>),
    /// A model element, by identity.
    Element(DeclarationId),
    /// No value: the candidate has no annotation of the metadata definition, or the feature has
    /// no value.
    Absent,
}

/// A view-filter comparison (KerML 8.4.4.9 `==`/`!=` and the `ScalarFunctions` order operators).
///
/// Equality is by value for scalars and by identity for elements; `!=` is the negation of `==`,
/// so an absent value is unequal to every value. Order is defined between numbers and between
/// strings; any other pairing, or an absent value, does not satisfy an order comparison.
fn filter_compare(op: FilterCompareOp, left: &FilterValue, right: &FilterValue) -> bool {
    use std::cmp::Ordering;
    let number = |value: &FilterValue| match value {
        FilterValue::Integer(value) => Some(*value as f64),
        FilterValue::Real(value) => Some(*value),
        _ => None,
    };
    let ordering = match (left, right) {
        (FilterValue::Absent, _) | (_, FilterValue::Absent) => None,
        (FilterValue::Boolean(a), FilterValue::Boolean(b)) => (a == b).then_some(Ordering::Equal),
        (FilterValue::String(a), FilterValue::String(b)) => Some(a.cmp(b)),
        (FilterValue::Element(a), FilterValue::Element(b)) => (a == b).then_some(Ordering::Equal),
        _ => match (number(left), number(right)) {
            (Some(a), Some(b)) => a.partial_cmp(&b),
            _ => None,
        },
    };
    match op {
        FilterCompareOp::Eq => ordering == Some(Ordering::Equal),
        FilterCompareOp::Ne => ordering != Some(Ordering::Equal),
        FilterCompareOp::Lt => ordering == Some(Ordering::Less),
        FilterCompareOp::Le => matches!(ordering, Some(Ordering::Less | Ordering::Equal)),
        FilterCompareOp::Gt => ordering == Some(Ordering::Greater),
        FilterCompareOp::Ge => matches!(ordering, Some(Ordering::Greater | Ordering::Equal)),
    }
}

/// Which metadata annotations of an element a query reads.
#[derive(Clone, Copy)]
enum AnnotationScope {
    /// Every annotation whose annotated element is the element, `about` clauses included.
    Annotated,
    /// Only annotations the element owns, as filter conditions read them.
    Owned,
}
