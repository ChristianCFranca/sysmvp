//! What a sequence view shows of an interaction (SysML 8.2.3.9, 9.2.20.2.7): the lifelines of its
//! parts and ports, the events on them, the messages and successions between events, and the order
//! that the two state.

use std::collections::{BTreeMap, BTreeSet};

use super::sequence_order::{
    order, OrderClosing, OrderEvent, OrderInput, OrderMessage, OrderPoint,
};
use super::{
    DiagramEdge, DiagramEdgeKind, DiagramElement, DiagramEndpointOccurrence,
    DiagramIncompleteReason, DiagramOccurrenceIdentity, DiagramRelationship,
    DiagramRelationshipKind, DiagramRelationshipTarget,
};
use crate::{
    ElementKind, MultiplicityBound, MultiplicityFacts, PublishedResolution, RelationshipProvenance,
    SourceLocation, SymbolId,
};

/// An interaction, as a sequence view draws it. Every index is into a list of this scene, except
/// `origin`, which is into the projection's `elements`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceScene {
    pub lifelines: Box<[DiagramSequenceLifeline]>,
    pub events: Box<[DiagramSequenceEvent]>,
    /// In declaration order.
    pub messages: Box<[DiagramSequenceMessage]>,
    /// The authored successions between two events, in declaration order.
    pub successions: Box<[DiagramSequenceSuccession]>,
    /// The parts of the interaction's life (`timeslice`) that hold messages of their own.
    pub phases: Box<[DiagramSequencePhase]>,
    /// The events from top to bottom.
    pub rows: Box<[DiagramSequenceRow]>,
    pub contradictions: Box<[DiagramSequenceContradiction]>,
}

/// What a lifeline hangs from, which names the keyword its head is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramSequenceHead {
    Part,
    Port,
    /// The subject and the actors of a case (8.2.3.21).
    Subject,
    Actor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceLifeline {
    pub occurrence: DiagramOccurrenceIdentity,
    pub head: DiagramSequenceHead,
    /// On the lifeline of a port (`sq-port`, 8.2.3.9): the lifeline of the part that has it, which
    /// comes just before the lifelines of its ports.
    pub owner: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceEvent {
    /// `None` when a message names the part or port itself (`from driver to station`), and so the
    /// model has no element for the event.
    pub occurrence: Option<DiagramOccurrenceIdentity>,
    pub lifeline: u32,
    /// The events it comes right after. Two events have an order exactly when these, with those of
    /// the phases around them, lead from one to the other.
    pub follows: Box<[u32]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceMessage {
    /// Index into the projection's `elements` of the message usage.
    pub origin: u32,
    pub label: Option<Box<str>>,
    pub source: DiagramSequenceEndpoint,
    pub target: DiagramSequenceEndpoint,
    pub phase: Option<u32>,
    pub provenance: RelationshipProvenance,
    pub source_location: SourceLocation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramSequenceEndpoint {
    /// The event, as an index into the scene's `events`.
    Resolved(u32),
    Ambiguous,
    Unresolved,
    Unsupported,
    OutsideLifeline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceSuccession {
    pub source: u32,
    pub target: u32,
    pub source_location: Option<SourceLocation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequencePhase {
    pub occurrence: DiagramOccurrenceIdentity,
    /// The phase that contains this one, which comes before it in the list.
    pub owner: Option<u32>,
    /// The phases with the same owner that it comes right after: all their events are before all of
    /// its own.
    pub follows: Box<[u32]>,
}

/// One height of the drawing. Its position asserts nothing: what the model does not order stands
/// in declaration order, and `follows` says what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceRow {
    /// Both ends of a message, one event, or the ends of messages that cross in transit.
    pub events: Box<[u32]>,
    pub phase: Option<u32>,
}

/// Statements that cannot all hold: each of these events would happen before itself. The last
/// declared one is left out of the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramSequenceContradiction {
    pub closing: DiagramSequenceClosing,
    pub events: Box<[u32]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramSequenceClosing {
    Message(u32),
    Succession(u32),
    /// A succession between phases, which has no line of its own.
    Phases,
}

/// The snapshot that an action starts with, or the one it ends with (SysML 7.17.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Snapshot {
    Start,
    Done,
}

impl Snapshot {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Done => "done",
        }
    }
}

/// The end of a succession that names a snapshot of an action (`first warm then heat.start;`).
#[derive(Debug, Clone)]
pub(super) struct SnapshotEnd {
    pub at: Snapshot,
    /// The action.
    pub of: DiagramOccurrenceIdentity,
    pub snapshot: DiagramOccurrenceIdentity,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum SuccessionEnd<'a> {
    Occurrence(&'a DiagramOccurrenceIdentity),
    Snapshot(&'a SnapshotEnd),
}

/// The successions that a snapshot in the middle of the order is an end of: something after the
/// start of an action, or before its end. The snapshots are no elements of the view.
#[derive(Debug, Default)]
pub(super) struct Snapshots {
    successions: Vec<DiagramEdge>,
    /// The action that each snapshot is of.
    of: BTreeMap<DiagramOccurrenceIdentity, DiagramOccurrenceIdentity>,
}

impl Snapshots {
    /// The edge of a succession with a snapshot at one end at least, when it says no more than one
    /// between the actions: before the start of an action is before the action, and after its end
    /// is after it. Any other one is kept here.
    pub(super) fn succession(
        &mut self,
        source: SuccessionEnd,
        target: SuccessionEnd,
        edge: impl Fn(&DiagramOccurrenceIdentity, &DiagramOccurrenceIdentity) -> DiagramEdge,
    ) -> Option<DiagramEdge> {
        let mut kept = false;
        let mut whole = true;
        let mut settle = |end, outer| match end {
            SuccessionEnd::Occurrence(occurrence) => occurrence.clone(),
            SuccessionEnd::Snapshot(end) => {
                whole = false;
                if end.at == outer {
                    return end.of.clone();
                }
                kept = true;
                self.of.insert(end.snapshot.clone(), end.of.clone());
                end.snapshot.clone()
            }
        };
        let edge = edge(
            &settle(source, Snapshot::Done),
            &settle(target, Snapshot::Start),
        );
        if whole {
            return None;
        }
        if kept {
            self.successions.push(edge);
            return None;
        }
        Some(edge)
    }
}

pub(super) fn sequence_scene(
    resolution: &PublishedResolution,
    roots: &BTreeSet<SymbolId>,
    elements: &[DiagramElement],
    relationships: &[DiagramRelationship],
    edges: &[DiagramEdge],
    snapshots: &Snapshots,
    reasons: &mut BTreeSet<DiagramIncompleteReason>,
) -> DiagramSequenceScene {
    let by_occurrence = elements
        .iter()
        .map(|element| (&element.occurrence_id, element))
        .collect::<BTreeMap<_, _>>();
    // In declaration order, not in the canonical order of the elements.
    let found = |wanted: &dyn Fn(&DiagramElement) -> bool| {
        let mut found = elements
            .iter()
            .enumerate()
            .filter(|(_, element)| wanted(element))
            .map(|(index, element)| (index as u32, element))
            .collect::<Vec<_>>();
        found.sort_by_key(|(_, element)| (element.source.document, element.source.range));
        found
    };
    let is_direct_member = |element: &DiagramElement| {
        element
            .owner
            .as_ref()
            .is_some_and(|owner| roots.contains(&owner.semantic_id()))
    };

    let mut phases = phases(resolution, &found, &is_direct_member);
    let phase_of = phases
        .iter()
        .enumerate()
        .map(|(index, phase)| (phase.occurrence.clone(), index as u32))
        .collect::<BTreeMap<_, _>>();
    let message_elements = found(&|element| {
        element.kind.conforms_to(ElementKind::FlowConnectionUsage)
            && (is_direct_member(element)
                || element
                    .owner
                    .as_ref()
                    .is_some_and(|owner| phase_of.contains_key(owner)))
    });
    let participants = found(&|element| {
        is_direct_member(element) && resolution.model.has_lifeline(element.semantic_id)
    });

    let mut events = Events {
        resolution,
        by_occurrence: &by_occurrence,
        participants: participants
            .iter()
            .map(|(_, element)| element.occurrence_id.clone())
            .collect(),
        snapshots: &snapshots.of,
        found: Vec::new(),
        index: BTreeMap::new(),
    };
    let mut messages = Vec::new();
    for (origin, element) in &message_elements {
        let source = events.endpoint(element, DiagramRelationshipKind::FlowSource, relationships);
        let target = events.endpoint(element, DiagramRelationshipKind::FlowTarget, relationships);
        if [&source, &target]
            .into_iter()
            .any(|end| matches!(end, DiagramSequenceEndpoint::OutsideLifeline))
        {
            reasons.insert(DiagramIncompleteReason::SequenceMessageEndpointOutsideLifeline);
        }
        messages.push(DiagramSequenceMessage {
            origin: *origin,
            label: element.name.clone(),
            source,
            target,
            phase: element
                .owner
                .as_ref()
                .and_then(|owner| phase_of.get(owner))
                .copied(),
            provenance: message_provenance(element, relationships),
            source_location: element.source,
        });
    }
    let ends = events.found.len();
    // An event that the interaction declares, or inherits from a more general one, is drawn without
    // a message too, and so is one that a succession of the interaction orders. Any other event
    // that a participant has from its type is not drawn, but it still orders the events around it.
    let declared_here = |element: &DiagramElement| {
        roots.iter().any(|root| {
            resolution
                .model
                .is_declared_in_interaction(element.semantic_id, *root)
        })
    };
    let ordered_here = edges
        .iter()
        .filter(|edge| {
            edge.kind == DiagramEdgeKind::Succession
                && declared_here(&elements[edge.origin as usize])
        })
        .flat_map(|edge| [&edge.source, &edge.target])
        .collect::<BTreeSet<_>>();
    let mut drawn = vec![true; ends];
    for (_, element) in found(&|element| is_event(resolution, element)) {
        let known = events.found.len();
        if let Some(event) = events.of_occurrence(&element.occurrence_id) {
            if event as usize == known {
                drawn.push(declared_here(element) || ordered_here.contains(&element.occurrence_id));
            }
        }
    }

    let end = |endpoint: &DiagramSequenceEndpoint| match endpoint {
        DiagramSequenceEndpoint::Resolved(event) => Some(*event),
        _ => None,
    };
    let message_of = message_elements
        .iter()
        .enumerate()
        .map(|(index, (_, element))| (&element.occurrence_id, index))
        .collect::<BTreeMap<_, _>>();
    // A succession between messages relates the end of one transfer to the start of the next.
    let drawn_point = |occurrence: &DiagramOccurrenceIdentity, starts: bool| {
        if let Some(phase) = phase_of.get(occurrence) {
            return Some(OrderPoint::Phase(*phase));
        }
        if let Some(message) = message_of.get(occurrence) {
            let message = &messages[*message];
            return end(if starts {
                &message.source
            } else {
                &message.target
            })
            .map(OrderPoint::Event);
        }
        let event = events.index.get(occurrence).copied();
        event
            .filter(|event| drawn[*event as usize])
            .map(OrderPoint::Event)
    };
    let mut succession_edges = edges
        .iter()
        .chain(&snapshots.successions)
        .filter(|edge| {
            edge.kind == DiagramEdgeKind::Succession
                && !resolution
                    .model
                    .is_optional_succession(elements[edge.origin as usize].semantic_id)
        })
        .collect::<Vec<_>>();
    succession_edges.sort_by_key(|edge| {
        edge.source_location
            .map(|location| (location.document, location.range))
    });
    let hidden = Hidden::of(
        &events,
        &succession_edges,
        relationships,
        &found(&|element| is_event(resolution, element)),
        &drawn_point,
    );
    let stated = succession_edges
        .iter()
        .filter_map(|edge| {
            let point = |occurrence, starts| {
                hidden
                    .point(occurrence)
                    .or_else(|| drawn_point(occurrence, starts))
            };
            let (earlier, later) = (point(&edge.source, false)?, point(&edge.target, true)?);
            // An event is an occurrence, which can take time: one message may end in it and the
            // next start in it. Only `first e then e` says that it comes before itself.
            let meet_in_one_event = earlier == later && edge.source != edge.target;
            (!meet_in_one_event).then_some((earlier, later, *edge))
        })
        .collect::<Vec<_>>();

    let (_, any_lifeline) = events.lifelines(|_| true);
    let order = order(&OrderInput {
        events: events
            .found
            .iter()
            .zip(&drawn)
            .map(|(event, drawn)| OrderEvent {
                lifeline: any_lifeline[events.line(event)],
                drawn: *drawn,
            })
            .collect(),
        messages: messages
            .iter()
            .map(|message| OrderMessage {
                source: end(&message.source),
                target: end(&message.target),
                phase: message.phase,
            })
            .collect(),
        successions: stated
            .iter()
            .map(|(earlier, later, _)| (*earlier, *later))
            .collect(),
        phases: phases.iter().map(|phase| phase.owner).collect(),
        hidden: hidden.happens.clone(),
        during: hidden.during.clone(),
    });

    report_omitted_messages(
        &found(&|element| {
            element.kind.conforms_to(ElementKind::FlowConnectionUsage)
                && !message_of.contains_key(&element.occurrence_id)
        }),
        roots,
        &events,
        reasons,
    );
    let element_of = |event: u32| {
        events.found[event as usize].occurrence.clone().or_else(|| {
            messages.iter().find_map(|message| {
                (end(&message.source) == Some(event) || end(&message.target) == Some(event))
                    .then(|| elements[message.origin as usize].occurrence_id.clone())
            })
        })
    };
    // A cycle can go through phases and through occurrences that are not drawn.
    let named_by = |point: &OrderPoint| match *point {
        OrderPoint::Event(event) => element_of(event),
        OrderPoint::Phase(phase) => Some(phases[phase as usize].occurrence.clone()),
        OrderPoint::Hidden(index) => hidden
            .occurrences
            .iter()
            .find(|(_, known)| **known == index)
            .map(|(occurrence, _)| (*snapshots.of.get(occurrence).unwrap_or(occurrence)).clone()),
    };
    for contradiction in &order.contradictions {
        let mut cycle = contradiction
            .cycle
            .iter()
            .filter_map(named_by)
            .collect::<Vec<_>>();
        cycle.dedup();
        if cycle.len() > 1 && cycle.first() == cycle.last() {
            cycle.pop();
        }
        reasons.insert(DiagramIncompleteReason::SequenceOrderingCycle {
            elements: cycle.into_boxed_slice(),
        });
    }

    // Hidden events leave the scene here, and the rest of the indexes close up.
    let mut kept = 0_u32;
    let position = drawn
        .iter()
        .map(|drawn| {
            drawn.then(|| {
                kept += 1;
                kept - 1
            })
        })
        .collect::<Vec<_>>();
    let mut successions = Vec::new();
    let mut succession_of = BTreeMap::new();
    for (index, (_, _, edge)) in stated.iter().enumerate() {
        let (Some(OrderPoint::Event(source)), Some(OrderPoint::Event(target))) = (
            drawn_point(&edge.source, false),
            drawn_point(&edge.target, true),
        ) else {
            continue;
        };
        if let (Some(source), Some(target)) = (position[source as usize], position[target as usize])
        {
            succession_of.insert(index as u32, successions.len() as u32);
            successions.push(DiagramSequenceSuccession {
                source,
                target,
                source_location: edge.source_location,
            });
        }
    }
    let (lifelines, lifeline_of) = events.lifelines(|event| drawn[event]);
    for (phase, follows) in phases.iter_mut().zip(&order.phase_follows) {
        phase.follows = follows.as_slice().into();
    }
    let placed = |event: &u32| position[*event as usize];
    DiagramSequenceScene {
        lifelines: lifelines.into_boxed_slice(),
        events: events
            .found
            .iter()
            .zip(&drawn)
            .zip(&order.event_follows)
            .filter(|((_, drawn), _)| **drawn)
            .map(|((event, _), follows)| DiagramSequenceEvent {
                occurrence: event.occurrence.clone(),
                lifeline: lifeline_of[events.line(event)],
                follows: follows.iter().filter_map(placed).collect(),
            })
            .collect(),
        // The ends of messages come first and are always drawn, so their indexes stay.
        messages: messages.into_boxed_slice(),
        successions: successions.into_boxed_slice(),
        phases: phases.into_boxed_slice(),
        rows: order
            .rows
            .iter()
            .map(|row| DiagramSequenceRow {
                events: row.events.iter().filter_map(placed).collect(),
                phase: row.phase,
            })
            .collect(),
        contradictions: order
            .contradictions
            .iter()
            .map(|contradiction| DiagramSequenceContradiction {
                closing: match contradiction.closing {
                    OrderClosing::Message(message) => DiagramSequenceClosing::Message(message),
                    OrderClosing::Succession(succession) => succession_of
                        .get(&succession)
                        .map_or(DiagramSequenceClosing::Phases, |succession| {
                            DiagramSequenceClosing::Succession(*succession)
                        }),
                },
                events: contradiction
                    .cycle
                    .iter()
                    .filter_map(|point| match point {
                        OrderPoint::Event(event) => placed(event),
                        _ => None,
                    })
                    .collect(),
            })
            .collect(),
    }
}

/// The timeslices of the interaction, each one before those it contains.
fn phases<'a>(
    resolution: &PublishedResolution,
    found: &impl Fn(&dyn Fn(&DiagramElement) -> bool) -> Vec<(u32, &'a DiagramElement)>,
    is_direct_member: &impl Fn(&DiagramElement) -> bool,
) -> Vec<DiagramSequencePhase> {
    let timeslices = found(&|element| {
        element.kind == ElementKind::OccurrenceUsage
            && resolution.model.is_timeslice(element.semantic_id)
    });
    let mut phases = Vec::<DiagramSequencePhase>::new();
    // A timeslice is declared after the one that contains it, so one pass finds every owner.
    for (_, element) in timeslices {
        let owner = element.owner.as_ref().and_then(|owner| {
            phases
                .iter()
                .position(|phase| phase.occurrence == *owner)
                .map(|owner| owner as u32)
        });
        if owner.is_some() || is_direct_member(element) {
            phases.push(DiagramSequencePhase {
                occurrence: element.occurrence_id.clone(),
                owner,
                follows: Box::default(),
            });
        }
    }
    phases
}

/// `event occurrence`, and the usages that are kinds of event occurrence usage: a performed
/// action (7.17.6), an exhibited state and an included use case.
fn is_event(resolution: &PublishedResolution, element: &DiagramElement) -> bool {
    matches!(
        element.kind,
        ElementKind::PerformActionUsage | ElementKind::ExhibitStateUsage
    ) || resolution.model.is_event_occurrence(element.semantic_id)
}

/// The occurrences that a succession names and the drawing has no place for: an occurrence outside
/// every lifeline, a snapshot, a message without ends, or a part of the life of a lifeline
/// (`timeslice`). They still order what is drawn around them and in them. An event is one of them
/// too when something happens during it, or when several usages stand for it (`event bell;`).
struct Hidden<'a> {
    occurrences: BTreeMap<&'a DiagramOccurrenceIdentity, u32>,
    /// Whether each of them happens: one that may not (`event occurrence pause [0..1];`) puts what
    /// comes before it before nothing else.
    happens: Vec<bool>,
    /// What each event usage stands for.
    stands_for: BTreeMap<&'a DiagramOccurrenceIdentity, &'a DiagramOccurrenceIdentity>,
    during: Vec<(OrderPoint, OrderPoint)>,
}

impl<'a> Hidden<'a> {
    fn of(
        events: &'a Events<'a>,
        successions: &[&'a DiagramEdge],
        relationships: &'a [DiagramRelationship],
        event_usages: &[(u32, &'a DiagramElement)],
        drawn_point: &impl Fn(&DiagramOccurrenceIdentity, bool) -> Option<OrderPoint>,
    ) -> Self {
        let event_usages = event_usages
            .iter()
            .map(|(_, element)| &element.occurrence_id)
            .collect::<BTreeSet<_>>();
        let stands_for = relationships
            .iter()
            .filter(|relationship| {
                relationship.kind == DiagramRelationshipKind::ReferenceSubsetting
                    && event_usages.contains(&relationship.source)
            })
            .filter_map(|relationship| match &relationship.target {
                DiagramRelationshipTarget::Resolved(target) => match &target.occurrence {
                    DiagramEndpointOccurrence::Resolved(target)
                        if events.by_occurrence.contains_key(target) =>
                    {
                        Some((&relationship.source, target))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect::<BTreeMap<_, _>>();
        let mut hidden = Self {
            occurrences: BTreeMap::new(),
            happens: Vec::new(),
            stands_for,
            during: Vec::new(),
        };
        let is_drawn = |occurrence: &DiagramOccurrenceIdentity| {
            drawn_point(occurrence, false).is_some() && drawn_point(occurrence, true).is_some()
        };
        // What a succession names, and what several usages stand for.
        let mut named = successions
            .iter()
            .flat_map(|edge| [&edge.source, &edge.target])
            .map(|occurrence| hidden.root(occurrence))
            .collect::<BTreeSet<_>>();
        named.extend(hidden.stands_for.values().map(|target| hidden.root(target)));
        named.extend(events.snapshots.values().map(|action| hidden.root(action)));
        named.retain(|occurrence| {
            !matches!(drawn_point(occurrence, true), Some(OrderPoint::Phase(_)))
        });
        // An event that nothing happens in needs no more than its own place.
        let mut holds = events
            .snapshots
            .values()
            .map(|action| hidden.root(action))
            .collect::<BTreeSet<_>>();
        for occurrence in events.index.keys().chain(event_usages.iter().copied()) {
            let root = hidden.root(occurrence);
            if root != occurrence {
                holds.insert(root);
            }
            let mut owner = events.owner(occurrence);
            while let Some(current) = owner {
                holds.insert(hidden.root(current));
                owner = events.owner(current);
            }
        }
        named.retain(|occurrence| !is_drawn(occurrence) || holds.contains(occurrence));
        for (index, occurrence) in named.into_iter().enumerate() {
            hidden.occurrences.insert(occurrence, index as u32);
            hidden
                .happens
                .push(!events.may_not_happen(occurrence, &is_drawn));
        }

        let around = |occurrence: &'a DiagramOccurrenceIdentity| {
            let mut owner = events.owner(occurrence);
            while let Some(current) = owner {
                if let Some(phase @ OrderPoint::Phase(_)) = drawn_point(current, true) {
                    return Some(phase);
                }
                if let Some(point) = hidden.point(current) {
                    return Some(point);
                }
                owner = events.owner(current);
            }
            None
        };
        let mut during = Vec::new();
        let inside = events
            .index
            .keys()
            .chain(event_usages.iter().copied())
            .chain(hidden.occurrences.keys().copied())
            .collect::<BTreeSet<_>>();
        for occurrence in inside {
            let own = hidden.point(occurrence);
            let place = drawn_point(occurrence, true).filter(|point| Some(*point) != own);
            during.extend(place.zip(own));
            // What stands for an event is where the event is: `event a.a1;` in a phase puts it there.
            let point = own
                .or(place)
                .or_else(|| drawn_point(hidden.root(occurrence), true));
            during.extend(point.zip(around(occurrence)));
        }
        // A message with one end goes from there, or to there.
        for occurrence in hidden.occurrences.keys() {
            let own = hidden.point(occurrence);
            during.extend(drawn_point(occurrence, false).zip(own));
        }
        during.retain(|(inside, around)| inside != around);
        during.sort();
        during.dedup();
        hidden.during = during;
        hidden
    }

    /// What this usage stands for in the end, itself when it is an occurrence of its own.
    fn root(&self, occurrence: &'a DiagramOccurrenceIdentity) -> &'a DiagramOccurrenceIdentity {
        let mut current = occurrence;
        // A chain of references is no longer than the references there are.
        for _ in 0..self.stands_for.len() {
            match self.stands_for.get(current) {
                Some(next) => current = next,
                None => break,
            }
        }
        current
    }

    fn point(&self, occurrence: &'a DiagramOccurrenceIdentity) -> Option<OrderPoint> {
        self.occurrences
            .get(self.root(occurrence))
            .copied()
            .map(OrderPoint::Hidden)
    }
}

struct FoundEvent {
    occurrence: Option<DiagramOccurrenceIdentity>,
    participant: usize,
    port: Option<DiagramOccurrenceIdentity>,
}

struct Events<'a> {
    resolution: &'a PublishedResolution,
    by_occurrence: &'a BTreeMap<&'a DiagramOccurrenceIdentity, &'a DiagramElement>,
    participants: Vec<DiagramOccurrenceIdentity>,
    /// The action of each snapshot that a succession names.
    snapshots: &'a BTreeMap<DiagramOccurrenceIdentity, DiagramOccurrenceIdentity>,
    found: Vec<FoundEvent>,
    index: BTreeMap<DiagramOccurrenceIdentity, u32>,
}

impl Events<'_> {
    fn endpoint(
        &mut self,
        message: &DiagramElement,
        kind: DiagramRelationshipKind,
        relationships: &[DiagramRelationship],
    ) -> DiagramSequenceEndpoint {
        let Some(relationship) = relationships.iter().find(|relationship| {
            relationship.source == message.occurrence_id && relationship.kind == kind
        }) else {
            return DiagramSequenceEndpoint::Unresolved;
        };
        let occurrence = match &relationship.target {
            DiagramRelationshipTarget::Resolved(target) => match &target.occurrence {
                DiagramEndpointOccurrence::Resolved(occurrence) => occurrence,
                DiagramEndpointOccurrence::Ambiguous(_) => {
                    return DiagramSequenceEndpoint::Ambiguous;
                }
                DiagramEndpointOccurrence::OutsideProjection => {
                    return DiagramSequenceEndpoint::OutsideLifeline;
                }
            },
            DiagramRelationshipTarget::Ambiguous(_) => return DiagramSequenceEndpoint::Ambiguous,
            DiagramRelationshipTarget::Unresolved => return DiagramSequenceEndpoint::Unresolved,
            DiagramRelationshipTarget::Unsupported => return DiagramSequenceEndpoint::Unsupported,
        };
        let event = if self.is_structure(occurrence) {
            // Every message to a part or a port has an event of its own there: a shared one would
            // order a request and its reply.
            self.locate(occurrence).map(|(participant, port)| {
                self.found.push(FoundEvent {
                    occurrence: None,
                    participant,
                    port,
                });
                self.found.len() as u32 - 1
            })
        } else {
            self.of_occurrence(occurrence)
        };
        event.map_or(
            DiagramSequenceEndpoint::OutsideLifeline,
            DiagramSequenceEndpoint::Resolved,
        )
    }

    /// The event of this occurrence, found now or before. `None` outside every lifeline.
    fn of_occurrence(&mut self, occurrence: &DiagramOccurrenceIdentity) -> Option<u32> {
        if let Some(event) = self.index.get(occurrence) {
            return Some(*event);
        }
        let (participant, port) = self.locate(occurrence)?;
        let event = self.found.len() as u32;
        self.found.push(FoundEvent {
            occurrence: Some(occurrence.clone()),
            participant,
            port,
        });
        self.index.insert(occurrence.clone(), event);
        Some(event)
    }

    /// The occurrence during which this one happens: the one that declares it, except for a
    /// participant and for what a `ref` usage takes from elsewhere.
    fn owner(&self, occurrence: &DiagramOccurrenceIdentity) -> Option<&DiagramOccurrenceIdentity> {
        if let Some(action) = self.snapshots.get(occurrence) {
            return Some(action);
        }
        let element = self.by_occurrence.get(occurrence)?;
        let elsewhere =
            element.declaration_prefix.contains(&"ref") && !is_event(self.resolution, element);
        if elsewhere || self.participants.contains(occurrence) {
            return None;
        }
        element.owner.as_ref()
    }

    /// Whether the model declares that this occurrence, or one that it happens in, is optional. The
    /// drawing shows an interaction in which everything it draws happens.
    fn may_not_happen(
        &self,
        occurrence: &DiagramOccurrenceIdentity,
        is_drawn: &impl Fn(&DiagramOccurrenceIdentity) -> bool,
    ) -> bool {
        let optional = |occurrence: &DiagramOccurrenceIdentity| {
            self.by_occurrence.get(occurrence).is_some_and(|element| {
                matches!(
                    element.multiplicity,
                    MultiplicityFacts::Declared {
                        lower: MultiplicityBound::Literal(0),
                        ..
                    } | MultiplicityFacts::Declared {
                        lower: MultiplicityBound::Unbounded,
                        upper: MultiplicityBound::Unbounded,
                        ..
                    }
                )
            })
        };
        std::iter::successors(Some(occurrence), |current| self.owner(current))
            .take_while(|current| !is_drawn(current))
            .any(optional)
    }

    fn is_structure(&self, occurrence: &DiagramOccurrenceIdentity) -> bool {
        self.participants.contains(occurrence)
            || self.by_occurrence.get(occurrence).is_some_and(|element| {
                matches!(
                    element.kind,
                    ElementKind::PartUsage | ElementKind::PortUsage | ElementKind::ItemUsage
                )
            })
    }

    /// The participant an occurrence belongs to, and the port it goes through.
    fn locate(
        &self,
        occurrence: &DiagramOccurrenceIdentity,
    ) -> Option<(usize, Option<DiagramOccurrenceIdentity>)> {
        let mut port = None;
        let mut current = Some(occurrence);
        // Bounded by the depth of the path, which a malformed owner chain cannot exceed.
        for _ in 0..=occurrence.semantic_path.len() {
            let here = current?;
            if let Some(participant) = self.participants.iter().position(|known| known == here) {
                return Some((participant, port));
            }
            let element = self.by_occurrence.get(here)?;
            if port.is_none() && element.kind == ElementKind::PortUsage {
                port = Some(here.clone());
            }
            current = element.owner.as_ref();
        }
        None
    }

    fn head(&self, occurrence: &DiagramOccurrenceIdentity) -> DiagramSequenceHead {
        let role = self
            .resolution
            .model
            .declaration_of(occurrence.semantic_id())
            .and_then(|declaration| self.resolution.model.effective_membership_role(declaration));
        match role {
            Some(crate::MembershipRole::Subject) => DiagramSequenceHead::Subject,
            Some(crate::MembershipRole::Actor) => DiagramSequenceHead::Actor,
            _ if self.by_occurrence[occurrence].kind == ElementKind::PortUsage => {
                DiagramSequenceHead::Port
            }
            _ => DiagramSequenceHead::Part,
        }
    }

    /// Each participant, then those of its ports that have an included event, in declaration
    /// order.
    fn lifelines(
        &self,
        included: impl Fn(usize) -> bool,
    ) -> (
        Vec<DiagramSequenceLifeline>,
        BTreeMap<DiagramOccurrenceIdentity, u32>,
    ) {
        let mut lifelines = Vec::new();
        let mut index = BTreeMap::new();
        for (participant, occurrence) in self.participants.iter().enumerate() {
            let owner = lifelines.len() as u32;
            index.insert(occurrence.clone(), owner);
            lifelines.push(DiagramSequenceLifeline {
                occurrence: occurrence.clone(),
                head: self.head(occurrence),
                owner: None,
            });
            let mut ports = self
                .found
                .iter()
                .enumerate()
                .filter(|(index, event)| event.participant == participant && included(*index))
                .filter_map(|(_, event)| event.port.clone())
                .collect::<Vec<_>>();
            ports.sort_by_key(|port| {
                let source = self.by_occurrence[port].source;
                (source.document, source.range, port.clone())
            });
            ports.dedup();
            for port in ports {
                index.insert(port.clone(), lifelines.len() as u32);
                lifelines.push(DiagramSequenceLifeline {
                    occurrence: port,
                    head: DiagramSequenceHead::Port,
                    owner: Some(owner),
                });
            }
        }
        (lifelines, index)
    }

    /// The part or port whose lifeline the event is on.
    fn line<'e>(&'e self, event: &'e FoundEvent) -> &'e DiagramOccurrenceIdentity {
        event
            .port
            .as_ref()
            .unwrap_or(&self.participants[event.participant])
    }
}

fn message_provenance(
    message: &DiagramElement,
    relationships: &[DiagramRelationship],
) -> RelationshipProvenance {
    let authored = relationships
        .iter()
        .filter(|relationship| {
            relationship.source == message.occurrence_id
                && matches!(
                    relationship.kind,
                    DiagramRelationshipKind::FlowSource | DiagramRelationshipKind::FlowTarget
                )
        })
        .all(|relationship| relationship.provenance == RelationshipProvenance::Authored);
    if authored {
        RelationshipProvenance::Authored
    } else {
        RelationshipProvenance::Implied
    }
}

/// A flow that the scene does not place is omitted content only when it is in a nested behaviour,
/// such as a sub-scenario or a structured action. A flow inside a participant, or inside any
/// definition, is that participant's internals and not a message of this interaction.
fn report_omitted_messages(
    flows: &[(u32, &DiagramElement)],
    roots: &BTreeSet<SymbolId>,
    events: &Events,
    reasons: &mut BTreeSet<DiagramIncompleteReason>,
) {
    let in_structure = |element: &DiagramElement| {
        let mut owner = element.owner.as_ref();
        while let Some(current) = owner {
            if roots.contains(&current.semantic_id()) {
                return false;
            }
            let Some(entry) = events.by_occurrence.get(current) else {
                return false;
            };
            if events.participants.contains(current)
                || [
                    ElementKind::Definition,
                    ElementKind::PartUsage,
                    ElementKind::PortUsage,
                    ElementKind::ItemUsage,
                ]
                .into_iter()
                .any(|kind| entry.kind.conforms_to(kind))
            {
                return true;
            }
            owner = entry.owner.as_ref();
        }
        false
    };
    let omitted = flows
        .iter()
        .filter(|(_, element)| !in_structure(element))
        .map(|(_, element)| element.occurrence_id.clone())
        .collect::<BTreeSet<_>>();
    if !omitted.is_empty() {
        reasons.insert(DiagramIncompleteReason::SequenceContentOmitted {
            elements: omitted.into_iter().collect(),
        });
    }
}
