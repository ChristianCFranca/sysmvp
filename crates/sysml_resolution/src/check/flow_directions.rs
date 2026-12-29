//! The direction of a flow against the directions of the features at its ends.
//!
//! SysML 7.16.1 describes a streaming flow as going from "the source output feature" to "the
//! target input feature", and 7.12.1 says that a transfer "can occur from the out features of one
//! port usage to the matching in features of connected port usages". `flow engine.p.fuel to
//! tank.p.fuel` with `fuel` going into the engine and out of the tank reads the other way round.
//!
//! No constraint forbids it: 8.2.2.16 (note 1) gives each end's feature the direction of the
//! feature it redefines, whichever that is, and `Transfers::Transfer::source::sourceOutput` has
//! none. So the model is legal, and what is reported here is modeling guidance.
//!
//! # Directions that read reversed on purpose
//!
//! A direction says how a feature looks from *outside* its owner. A flow between a part or action
//! and something inside it sees the outer one from inside, where its `in` features are what there
//! is to take from and its `out` features are what there is to deliver to: `flow inlet.fuel to
//! pump.fuel` within a part with an `inlet` port, or an action's own parameter passed on to a step
//! of it. An end is therefore not judged when its owner holds the owner of the other end.
//!
//! A flow between a part and an action that is not inside it is not judged at all: the action may
//! be the one the part performs, declared in another tree, and then the part is the outer end.
//!
//! An end is not judged either when its feature has no direction or is `inout`, when a name on its
//! way did not resolve, or when its port is typed both by a definition and by its conjugate.
//!
//! Nor is one that goes through a port nested in a conjugated port. SysML 7.12.3 reverses the
//! directed features of the port definition, which says nothing about those of a port nested in
//! it, while the OMG Arrowhead example relies on their being reversed too.

use std::collections::BTreeSet;

use crate::check::access::FlowEndForm;
use crate::check::conformance::Family;
use crate::check::host::RELATED_FLOW_END;
use crate::lower::facts::{AuthoredReference, ParameterDirection};
use crate::model::element_kind::{effective_direction, element_kind};
use crate::model::resolver::SemanticModel;
use crate::model::{AuthoredReferenceId, DeclarationId, DeclarationKind, ReferenceKind};
use crate::resolve::results::{ResolutionError, ResolutionStatus};
use crate::type_query::{Conformance, SpecializationScope};
use crate::{Diagnostic, DiagnosticCode, DiagnosticSeverity};
use source_identity::SourceRole;
use sysml_contract::ElementKind;

/// Two ports whose connection is already reported as going the wrong way, smaller identity first.
pub(crate) type PortPair = (DeclarationId, DeclarationId);

/// The pair two ports make, in either order.
pub(crate) fn port_pair(left: DeclarationId, right: DeclarationId) -> PortPair {
    (left.min(right), left.max(right))
}

/// One end of a flow: `engine.p.fuel` takes `fuel` from `p`.
struct FlowDirectionEnd<'a> {
    reference: &'a AuthoredReference,
    /// The feature the payload is taken from or delivered to.
    feature: DeclarationId,
    /// The feature it is taken through, the one before the last dot.
    through: DeclarationId,
    /// The features named on the way, as in `engine.p.fuel`.
    spelling: String,
    /// Its direction as seen from `through`, when it has one.
    direction: Option<ParameterDirection>,
    /// Whether a `~` typing of `through` reversed that direction.
    conjugated: bool,
    /// The part or action that has the feature, or `None` when it cannot be placed.
    place: Option<Place>,
}

impl FlowDirectionEnd<'_> {
    /// `'engine.p.fuel', which is `in``, naming the `~` when that is what makes it so.
    fn text(&self, direction: &str) -> String {
        let conjugated = if self.conjugated {
            " (the `~` of its port reverses it)"
        } else {
            ""
        };
        format!("'{}', which is `{direction}`{conjugated}", self.spelling)
    }
}

/// Where the owner of a flow end is, as seen from the flow.
struct Place {
    /// How many owners out from the flow the first name of `path` is declared.
    level: usize,
    /// The features from there to the owner. Empty when the owner is the one at `level`.
    path: Vec<DeclarationId>,
}

impl Place {
    /// Whether `self` is `other` or has it inside.
    fn holds(&self, other: &Self) -> bool {
        if self.path.is_empty() {
            self.level >= other.level
        } else {
            self.level == other.level && other.path.starts_with(&self.path)
        }
    }
}

impl<D> SemanticModel<D> {
    /// Reports a flow that leaves an `in` feature or arrives at an `out` one, once per flow.
    ///
    /// `reversed_ports` are the port pairs whose connection already carries a direction warning,
    /// and `mismatched` the flows already reported for the types of their items. A flow with one
    /// wrong end is the same mistake there and is not reported again.
    pub(crate) fn collect_flow_directions(
        &self,
        declared: &[DeclarationId],
        reversed_ports: &BTreeSet<PortPair>,
        mismatched: &BTreeSet<DeclarationId>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), ResolutionError> {
        for flow in declared.iter().copied() {
            if !matches!(
                self.kind_of(flow),
                Some(DeclarationKind::Flow | DeclarationKind::SuccessionFlow)
            ) {
                continue;
            }
            let end = |kind| match self.authored_references(flow, &[kind])[..] {
                [(id, reference)] => self.flow_direction_end(flow, id, reference),
                _ => None,
            };
            let (Some(source), Some(target)) = (
                end(ReferenceKind::FlowSource),
                end(ReferenceKind::FlowTarget),
            ) else {
                continue;
            };
            let (Some(source_place), Some(target_place)) = (&source.place, &target.place) else {
                continue;
            };
            if !source_place.holds(target_place)
                && !target_place.holds(source_place)
                && self.is_action_side(source.through) != self.is_action_side(target.through)
            {
                continue;
            }
            let source_reversed = source.direction == Some(ParameterDirection::In)
                && !source_place.holds(target_place);
            let target_reversed = target.direction == Some(ParameterDirection::Out)
                && !target_place.holds(source_place);
            let already_reported = || {
                mismatched.contains(&flow)
                    || reversed_ports.contains(&port_pair(
                        self.connected_port(source.through),
                        self.connected_port(target.through),
                    ))
            };
            let (at, message) = match (source_reversed, target_reversed) {
                (true, true) => (
                    source.reference,
                    format!(
                        "This flow runs backwards: it leaves {}, and arrives at {}. Swap its ends (modeling guidance: SysML allows it).",
                        source.text("in"),
                        target.text("out"),
                    ),
                ),
                (true, false) if !already_reported() => (
                    source.reference,
                    format!(
                        "This flow leaves {}, but a flow takes what it carries from an `out` feature (modeling guidance: SysML allows it).",
                        source.text("in"),
                    ),
                ),
                (false, true) if !already_reported() => (
                    target.reference,
                    format!(
                        "This flow arrives at {}, but a flow delivers what it carries to an `in` feature (modeling guidance: SysML allows it).",
                        target.text("out"),
                    ),
                ),
                _ => continue,
            };
            let mut diagnostic = self.reference_message_diagnostic(
                at,
                DiagnosticCode::FlowEndDirectionReversed,
                DiagnosticSeverity::Warning,
                message,
                None,
            )?;
            diagnostic.related = [&source, &target]
                .into_iter()
                .map(|end| end.feature)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|feature| self.related_declaration(feature, RELATED_FLOW_END))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            diagnostics.push(diagnostic);
        }
        Ok(())
    }

    fn flow_direction_end<'a>(
        &self,
        flow: DeclarationId,
        id: AuthoredReferenceId,
        reference: &'a AuthoredReference,
    ) -> Option<FlowDirectionEnd<'a>> {
        if !matches!(self.flow_end_form(flow, reference), FlowEndForm::Dotted)
            || !reference.member_access_narrowings.is_empty()
        {
            return None;
        }
        let features = self.chained_features(id, reference)?;
        let (feature, owners) = features.split_last()?;
        let through = *owners.last()?;
        let (direction, conjugated) = match self.direction_through(through, *feature) {
            Some((direction, conjugated)) if !self.is_nested_in_conjugated_port(owners) => {
                (Some(direction), conjugated)
            }
            _ => (None, false),
        };
        Some(FlowDirectionEnd {
            reference,
            feature: *feature,
            through,
            spelling: features
                .iter()
                .map(|feature| self.known_name(*feature))
                .collect::<Vec<_>>()
                .join("."),
            direction,
            conjugated,
            place: self.flow_end_place(flow, owners),
        })
    }

    /// The features a dotted reference names, first to last, when all of them settled.
    fn chained_features(
        &self,
        id: AuthoredReferenceId,
        reference: &AuthoredReference,
    ) -> Option<Vec<DeclarationId>> {
        self.settled_target(id)?;
        let path = self.resolution.member_access_paths.get(&id)?;
        reference
            .chaining_feature_ends
            .iter()
            .map(|end| match path.get(*end as usize)? {
                ResolutionStatus::Resolved(feature) => Some(*feature),
                _ => None,
            })
            .collect()
    }

    /// Whether a port above the last of `owners` is conjugated, following a connector end to the
    /// port it stands for.
    fn is_nested_in_conjugated_port(&self, owners: &[DeclarationId]) -> bool {
        let Some((last, above)) = owners.split_last() else {
            return false;
        };
        let is_conjugated = |port: DeclarationId| {
            self.types
                .effective_types(port)
                .iter()
                .any(|(definition, _)| self.typed_through_conjugation(port, *definition))
        };
        let above_end = |end: DeclarationId| {
            let references = if self.is_connector_end_feature(end) {
                self.authored_references(end, &[ReferenceKind::References])
            } else {
                Vec::new()
            };
            references
                .into_iter()
                .filter_map(|(id, reference)| self.chained_features(id, reference))
                .any(|features| {
                    features
                        .split_last()
                        .is_some_and(|(_, above)| above.iter().any(|port| is_conjugated(*port)))
                })
        };
        above.iter().any(|port| is_conjugated(*port))
            || above_end(*last)
            || above.iter().any(|end| above_end(*end))
    }

    /// The direction `feature` has as seen from `through`, and whether a conjugated typing of
    /// `through` reversed it (KerML `Type::directionOf`, SysML 8.3.12.2).
    fn direction_through(
        &self,
        through: DeclarationId,
        feature: DeclarationId,
    ) -> Option<(ParameterDirection, bool)> {
        let authored = self
            .storage
            .declaration_facts(feature)
            .and_then(|facts| facts.direction);
        let direction = effective_direction(self.effective_membership_role(feature), authored)?;
        let conjugated = self.is_seen_conjugated(through, feature)?;
        Some(match (direction, conjugated) {
            (ParameterDirection::In, true) => (ParameterDirection::Out, true),
            (ParameterDirection::Out, true) => (ParameterDirection::In, true),
            _ => (direction, false),
        })
    }

    /// Whether `through` has `feature` by way of a conjugated typing (`p : ~FuelPort`). `None`
    /// when it has it both ways.
    fn is_seen_conjugated(&self, through: DeclarationId, feature: DeclarationId) -> Option<bool> {
        let Some(owner) = self
            .storage
            .declaration(feature)
            .and_then(|feature| feature.owner)
        else {
            return Some(false);
        };
        let mut ways = self
            .types
            .effective_types(through)
            .iter()
            .map(|(definition, _)| *definition)
            .filter(|definition| self.has_members_of(*definition, owner))
            .map(|definition| self.typed_through_conjugation(through, definition))
            .collect::<BTreeSet<_>>();
        let way = ways.pop_first().unwrap_or(false);
        ways.is_empty().then_some(way)
    }

    /// Whether `ty` is `owner` or inherits from it.
    fn has_members_of(&self, ty: DeclarationId, owner: DeclarationId) -> bool {
        self.conformance(ty, owner, SpecializationScope::AnySpecialization) == Conformance::Conforms
    }

    /// The place of the part or action that has a flow end, from the features before its last dot.
    ///
    /// A port belongs to the boundary of its owner, so it is dropped from the end of the path. An
    /// end feature stays: the two port ends of an interface are not on the boundary of one thing.
    fn flow_end_place(&self, flow: DeclarationId, owners: &[DeclarationId]) -> Option<Place> {
        // `self` and `that` name the context by way of a library feature.
        if owners.iter().any(|owner| self.is_library_feature(*owner)) {
            return None;
        }
        let owner_of = |id: DeclarationId| self.storage.declaration(id)?.owner;
        let scopes =
            std::iter::successors(owner_of(flow), |scope| owner_of(*scope)).collect::<Vec<_>>();
        let first = *owners.first()?;
        let mut path = owners;
        while let Some((last, before)) = path.split_last() {
            let is_boundary_port =
                matches!(self.declaration_family(*last), Some((Family::Port, _)))
                    && !self.is_end_feature(*last)
                    && (!before.is_empty()
                        || owner_of(*last)
                            .and_then(|owner| self.kind_of(owner))
                            .is_some_and(|kind| element_kind(kind).conforms_to(ElementKind::Type)));
            if !is_boundary_port {
                break;
            }
            path = before;
        }
        // `vehicle.tank` written inside `vehicle` is the `tank` declared there.
        for (index, owner) in path.iter().enumerate().rev() {
            if let Some(level) = scopes.iter().position(|scope| scope == owner) {
                return Some(Place {
                    level,
                    path: path[index + 1..].to_vec(),
                });
            }
        }
        let first_owner = owner_of(first)?;
        let level = scopes.iter().position(|scope| {
            self.has_members_of(*scope, first_owner)
                || self
                    .types
                    .effective_types(*scope)
                    .iter()
                    .any(|(ty, _)| self.has_members_of(*ty, first_owner))
        })?;
        Some(Place {
            level,
            path: path.to_vec(),
        })
    }

    fn is_library_feature(&self, feature: DeclarationId) -> bool {
        self.storage
            .declaration(feature)
            .and_then(|declaration| self.storage.document(declaration.document))
            .is_some_and(|document| document.role == SourceRole::StandardLibrary)
    }

    /// Whether a flow end belongs to an action, a calculation or another behavior, rather than to
    /// a part, an item or a port.
    fn is_action_side(&self, through: DeclarationId) -> bool {
        self.kind_of(through)
            .is_some_and(|kind| element_kind(kind).conforms_to(ElementKind::Step))
    }

    /// The port an interface end stands for (`end s ::> tank.p`), or the feature itself.
    fn connected_port(&self, through: DeclarationId) -> DeclarationId {
        match self.settled_targets(through, &[ReferenceKind::References])[..] {
            [port] if self.is_connector_end_feature(through) => port,
            _ => through,
        }
    }
}
