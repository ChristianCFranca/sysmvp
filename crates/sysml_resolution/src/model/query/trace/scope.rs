//! The whole trace of an element, and the relationships between the elements of a set: what a view
//! of a trace exposes, and what it draws between the boxes.

use super::*;
use crate::trace_query::{TraceReach, TraceTarget, TraceTie};

impl<D> SemanticModel<D> {
    /// Every element the trace of `symbol` reaches, itself apart, nearest first on each side and
    /// in source order at one distance.
    pub(crate) fn trace_reach(&self, index: &TraceIndex, symbol: SymbolId) -> Box<[TraceReach]> {
        let Ok(id) = self.single_declaration::<()>(symbol) else {
            return Box::default();
        };
        // A statement such as `satisfy a by b` has ends, not a trace of its own.
        if self.relation_only(index, id).is_some() {
            return Box::default();
        }
        let mut reached = BTreeMap::<DeclarationId, (Option<u32>, Option<u32>, bool)>::new();
        for side in [TraceSide::Why, TraceSide::How] {
            let mut seen = BTreeSet::from([(id, Vec::new())]);
            let mut level = 1;
            let mut pending = vec![(id, Vec::new())];
            while !pending.is_empty() {
                let mut next = Vec::new();
                for (element, within) in pending {
                    for link in self.trace_links(index, element, &within, side) {
                        let Ok(target) = link.end.target else {
                            continue;
                        };
                        let place = (target, link.end.within);
                        if !seen.insert(place.clone()) {
                            continue;
                        }
                        if target != id {
                            let (why, how, _) = reached.entry(target).or_default();
                            let known = match side {
                                TraceSide::Why => why,
                                TraceSide::How => how,
                            };
                            known.get_or_insert(level);
                        }
                        next.push(place);
                    }
                }
                pending = next;
                level += 1;
            }
        }
        if let QueryAnswer::Resolved(laterals) = self.trace_laterals(index, symbol).answer {
            for lateral in laterals.iter() {
                let TraceTarget::Element(target) = lateral.target else {
                    continue;
                };
                if let Some(target) = self.declaration_of(target).filter(|target| *target != id) {
                    reached.entry(target).or_default().2 = true;
                }
            }
        }
        let mut reached = reached
            .into_iter()
            .filter_map(|(target, (why, how, related))| {
                let reach = TraceReach {
                    identity: self.symbol_id(target)?,
                    why,
                    how,
                    related,
                    named: self.normative_qualified_name(target, 0).is_some(),
                };
                // On both sides, it goes with those that say why.
                let side = match (why, how) {
                    (Some(_), _) => 0,
                    (None, Some(_)) => 1,
                    (None, None) => 2,
                };
                Some(((side, why.or(how)), self.source_location(target)?, reach))
            })
            .collect::<Vec<_>>();
        reached.sort_by(|(left, at, _), (right, other, _)| {
            left.cmp(right).then_with(|| self.source_order(at, other))
        });
        reached.into_iter().map(|(_, _, reach)| reach).collect()
    }

    /// Whether the trace of `symbol` reaches an element that a view can expose. Much cheaper than
    /// [`Self::trace_reach`]: a menu asks it of every element on screen.
    pub(crate) fn has_trace(&self, index: &TraceIndex, symbol: SymbolId) -> bool {
        let Ok(id) = self.single_declaration::<()>(symbol) else {
            return false;
        };
        if self.relation_only(index, id).is_some() {
            return false;
        }
        let named = |target: DeclarationId| {
            target != id && self.normative_qualified_name(target, 0).is_some()
        };
        [TraceSide::Why, TraceSide::How].into_iter().any(|side| {
            self.trace_links(index, id, &[], side)
                .iter()
                .any(|link| link.end.target.as_ref().is_ok_and(|target| named(*target)))
        }) || matches!(
            self.trace_laterals(index, symbol).answer,
            QueryAnswer::Resolved(laterals) if laterals.iter().any(|lateral| matches!(
                lateral.target,
                TraceTarget::Element(target) if self.declaration_of(target).is_some_and(named)
            ))
        )
    }

    /// The trace relationships between the elements of `symbols`, each once.
    ///
    /// What an element inherits from a general element that is in the set too is said there.
    pub(crate) fn trace_ties(&self, index: &TraceIndex, symbols: &[SymbolId]) -> Box<[TraceTie]> {
        let elements = symbols
            .iter()
            .filter_map(|symbol| Some((self.declaration_of(*symbol)?, *symbol)))
            .collect::<BTreeMap<_, _>>();
        let mut ties = BTreeMap::new();
        for (&id, &symbol) in &elements {
            for side in [TraceSide::Why, TraceSide::How] {
                for link in self.trace_links(index, id, &[], side) {
                    let Some(other) = link.end.target.ok().and_then(|end| elements.get(&end))
                    else {
                        continue;
                    };
                    if *other == symbol || link.via.is_some_and(|via| elements.contains_key(&via)) {
                        continue;
                    }
                    let (lower, upper) = match side {
                        TraceSide::Why => (symbol, *other),
                        TraceSide::How => (*other, symbol),
                    };
                    let location = match link.statement {
                        Some(statement) => Some(index.statements[statement].location),
                        // A typing or a specialization is in the declaration of the lower one.
                        None => self
                            .declaration_of(lower)
                            .and_then(|lower| self.source_location(lower)),
                    };
                    if let Some(location) = location {
                        ties.entry((lower, upper, link.kind)).or_insert(location);
                    }
                }
            }
        }
        for statement in index
            .statements
            .iter()
            .filter(|statement| statement.is_lateral())
        {
            let ends = |ends: &[End]| {
                ends.iter()
                    .filter_map(|end| elements.get(end.target.as_ref().ok()?).copied())
                    .collect::<Vec<_>>()
            };
            let (lower, upper) = (ends(&statement.lower), ends(&statement.upper));
            let pairs = match statement.kind {
                // Every end of a connection is related to every other one.
                TraceKind::Connection => upper
                    .iter()
                    .enumerate()
                    .flat_map(|(at, first)| upper[at + 1..].iter().map(|other| (*other, *first)))
                    .collect::<Vec<_>>(),
                _ => lower
                    .iter()
                    .flat_map(|client| upper.iter().map(|supplier| (*client, *supplier)))
                    .collect(),
            };
            for (lower, upper) in pairs.into_iter().filter(|(lower, upper)| lower != upper) {
                ties.entry((lower, upper, statement.kind))
                    .or_insert(statement.location);
            }
        }
        ties.into_iter()
            .map(|((lower, upper, kind), location)| TraceTie {
                lower,
                upper,
                kind,
                location,
            })
            .collect()
    }
}
