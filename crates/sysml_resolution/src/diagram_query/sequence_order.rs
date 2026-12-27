//! The order a sequence view shows: only what the model states.
//!
//! A message states that its source event happens before its target event (SysML 9.2.9.2.3), and a
//! succession that one occurrence ends before the next one starts (7.13.5). Both are partial: two
//! events that nothing relates have no order, and the drawing says so instead of inventing one.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// An end of a succession: an event, or a phase of the interaction (a `timeslice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum OrderPoint {
    Event(u32),
    Phase(u32),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct OrderEvent {
    pub lifeline: u32,
    /// Whether the event has a height. An inherited event that no message reaches still orders the
    /// events around it.
    pub drawn: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct OrderMessage {
    pub source: Option<u32>,
    pub target: Option<u32>,
    pub phase: Option<u32>,
}

/// Messages and successions are in declaration order, which settles only ties.
#[derive(Debug, Default)]
pub(super) struct OrderInput {
    pub events: Vec<OrderEvent>,
    pub messages: Vec<OrderMessage>,
    pub successions: Vec<(OrderPoint, OrderPoint)>,
    /// The phase that contains each phase. A phase follows the one that contains it.
    pub phases: Vec<Option<u32>>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct OrderRow {
    pub events: Vec<u32>,
    pub phase: Option<u32>,
    pub unordered_with: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct OrderStretch {
    pub first: u32,
    pub last: u32,
    pub unordered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OrderClosing {
    Message(u32),
    Succession(u32),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct OrderContradiction {
    /// The last declared statement of the cycle, which is left out of the order.
    pub closing: OrderClosing,
    /// The events of the cycle, from the one the statement puts later to the one it puts earlier.
    pub events: Vec<u32>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Order {
    pub rows: Vec<OrderRow>,
    pub stretches: Vec<OrderStretch>,
    pub contradictions: Vec<OrderContradiction>,
}

pub(super) fn order(input: &OrderInput) -> Order {
    let (graph, contradictions) = precedence(input);
    let events = Reach::of(&graph);
    let mut level = levels(input, &graph, &events);
    let crossings = crossings(input, &graph, &level);
    for (message, crossing) in crossings.iter().enumerate() {
        if crossing.is_some() {
            level[message] = false;
        }
    }
    let units = units(input, &graph, &events, &level);
    let reach = Reach::of(&units.graph);
    let sequence = arrange(input, &units);
    let rows = rows(input, &units, &reach, &crossings, sequence);
    Order {
        stretches: stretches(&rows, &reach),
        rows: rows
            .iter()
            .enumerate()
            .map(|(index, row)| OrderRow {
                events: row
                    .units
                    .iter()
                    .flat_map(|unit| units.events[*unit].iter().copied())
                    .filter(|event| input.events[*event as usize].drawn)
                    .collect(),
                phase: units.phase[row.units[0]],
                unordered_with: (0..index)
                    .filter(|above| !row_precedes(&reach, &rows[*above], row))
                    .map(|above| above as u32)
                    .collect(),
            })
            .collect(),
        contradictions,
    }
}

type Graph = Vec<BTreeSet<usize>>;

/// Events first, then the start and the end of each phase: what happens in a phase happens after
/// its start and before its end (`HappensDuring`, KerML 9.2.4), so a succession between two phases
/// orders every event in them.
fn phase_start(input: &OrderInput, phase: u32) -> usize {
    input.events.len() + 2 * phase as usize
}

fn phase_end(input: &OrderInput, phase: u32) -> usize {
    phase_start(input, phase) + 1
}

fn precedence(input: &OrderInput) -> (Graph, Vec<OrderContradiction>) {
    let nodes = input.events.len() + 2 * input.phases.len();
    let mut structure = Vec::new();
    let mut statements = Vec::new();
    for (index, message) in input.messages.iter().enumerate() {
        if let (Some(source), Some(target)) = (message.source, message.target) {
            statements.push((
                source as usize,
                target as usize,
                OrderClosing::Message(index as u32),
            ));
        }
        if let Some(phase) = message.phase {
            for event in [message.source, message.target].into_iter().flatten() {
                structure.push((phase_start(input, phase), event as usize));
                structure.push((event as usize, phase_end(input, phase)));
            }
        }
    }
    for (phase, owner) in input.phases.iter().enumerate() {
        let phase = phase as u32;
        structure.push((phase_start(input, phase), phase_end(input, phase)));
        if let Some(owner) = owner {
            structure.push((phase_start(input, *owner), phase_start(input, phase)));
            structure.push((phase_end(input, phase), phase_end(input, *owner)));
        }
    }
    for (index, (earlier, later)) in input.successions.iter().enumerate() {
        let earlier = match *earlier {
            OrderPoint::Event(event) => event as usize,
            OrderPoint::Phase(phase) => phase_end(input, phase),
        };
        let later = match *later {
            OrderPoint::Event(event) => event as usize,
            OrderPoint::Phase(phase) => phase_start(input, phase),
        };
        statements.push((earlier, later, OrderClosing::Succession(index as u32)));
    }

    let mut graph: Graph = vec![BTreeSet::new(); nodes];
    for (earlier, later) in &structure {
        graph[*earlier].insert(*later);
    }
    let contained = graph.clone();
    for (earlier, later, _) in &statements {
        graph[*earlier].insert(*later);
    }
    if topological(&graph, |node| node).is_some() {
        return (graph, Vec::new());
    }
    // Some statements contradict each other. Take them one at a time, messages first, and leave
    // out each one that would close a cycle.
    let mut graph = contained;
    let mut contradictions = Vec::new();
    for (earlier, later, closing) in statements {
        match path(&graph, later, earlier) {
            Some(cycle) => contradictions.push(OrderContradiction {
                closing,
                events: cycle
                    .into_iter()
                    .filter(|node| *node < input.events.len())
                    .map(|node| node as u32)
                    .collect(),
            }),
            None => {
                graph[earlier].insert(later);
            }
        }
    }
    (graph, contradictions)
}

/// A shortest path from `from` to `to`, both included. One node is a path to itself.
fn path(graph: &Graph, from: usize, to: usize) -> Option<Vec<usize>> {
    let mut parents = BTreeMap::from([(from, from)]);
    let mut pending = VecDeque::from([from]);
    while let Some(node) = pending.pop_front() {
        if node == to {
            let mut path = vec![to];
            let mut current = to;
            while current != from {
                current = parents[&current];
                path.push(current);
            }
            path.reverse();
            return Some(path);
        }
        for next in &graph[node] {
            if !parents.contains_key(next) {
                parents.insert(*next, node);
                pending.push_back(*next);
            }
        }
    }
    None
}

/// The nodes in an order that respects the graph, the smallest key first among those that are
/// free. `None` when the graph has a cycle.
fn topological<K: Ord>(graph: &Graph, key: impl Fn(usize) -> K) -> Option<Vec<usize>> {
    let mut incoming = vec![0_usize; graph.len()];
    for later in graph.iter().flatten() {
        incoming[*later] += 1;
    }
    let mut free = (0..graph.len())
        .filter(|node| incoming[*node] == 0)
        .map(|node| (key(node), node))
        .collect::<BTreeSet<_>>();
    let mut sorted = Vec::with_capacity(graph.len());
    while let Some((_, node)) = free.pop_first() {
        sorted.push(node);
        for later in &graph[node] {
            incoming[*later] -= 1;
            if incoming[*later] == 0 {
                free.insert((key(*later), *later));
            }
        }
    }
    (sorted.len() == graph.len()).then_some(sorted)
}

/// Which nodes each node of an acyclic graph precedes.
struct Reach {
    words: usize,
    bits: Vec<u64>,
}

impl Reach {
    fn of(graph: &Graph) -> Self {
        let words = graph.len().div_ceil(64);
        let mut bits = vec![0_u64; words * graph.len()];
        let sorted = topological(graph, |node| node).expect("cycles are cut before this");
        for node in sorted.into_iter().rev() {
            for later in &graph[node] {
                bits[node * words + later / 64] |= 1 << (later % 64);
                for word in 0..words {
                    bits[node * words + word] |= bits[later * words + word];
                }
            }
        }
        Self { words, bits }
    }

    fn precedes(&self, earlier: usize, later: usize) -> bool {
        self.bits[earlier * self.words + later / 64] & (1 << (later % 64)) != 0
    }
}

/// The messages whose two events can share a height: nothing happens between them, and no other
/// message already holds one of them at its own height.
fn levels(input: &OrderInput, graph: &Graph, reach: &Reach) -> Vec<bool> {
    let mut held = BTreeSet::new();
    input
        .messages
        .iter()
        .map(|message| {
            let (Some(source), Some(target)) = (message.source, message.target) else {
                return false;
            };
            let level = input.events[source as usize].lifeline
                != input.events[target as usize].lifeline
                && graph[source as usize].contains(&(target as usize))
                && !graph[source as usize]
                    .iter()
                    .any(|between| reach.precedes(*between, target as usize))
                && !held.contains(&source)
                && !held.contains(&target);
            if level {
                held.extend([source, target]);
            }
            level
        })
        .collect()
}

/// The messages that cross in transit: at one height each, they would contradict the order. Each
/// group has its own number.
fn crossings(input: &OrderInput, graph: &Graph, level: &[bool]) -> Vec<Option<usize>> {
    let mut unit_of = (0..graph.len()).collect::<Vec<_>>();
    for (message, _) in input
        .messages
        .iter()
        .zip(level)
        .filter(|(_, level)| **level)
    {
        if let (Some(source), Some(target)) = (message.source, message.target) {
            unit_of[target as usize] = source as usize;
        }
    }
    let mut contracted: Graph = vec![BTreeSet::new(); graph.len()];
    for (earlier, later) in graph
        .iter()
        .enumerate()
        .flat_map(|(earlier, laters)| laters.iter().map(move |later| (earlier, *later)))
    {
        if unit_of[earlier] != unit_of[later] {
            contracted[unit_of[earlier]].insert(unit_of[later]);
        }
    }
    let components = components(&contracted);
    let mut members = BTreeMap::<usize, usize>::new();
    for component in &components {
        *members.entry(*component).or_default() += 1;
    }
    input
        .messages
        .iter()
        .zip(level)
        .map(|(message, level)| {
            let component = components[message.source? as usize];
            (*level && members[&component] > 1).then_some(component)
        })
        .collect()
}

/// The strongly connected component of each node (Tarjan), without recursion.
fn components(graph: &Graph) -> Vec<usize> {
    const UNSEEN: usize = usize::MAX;
    let mut index = vec![UNSEEN; graph.len()];
    let mut low = vec![0; graph.len()];
    let mut component = vec![UNSEEN; graph.len()];
    let mut open = Vec::new();
    let mut next_index = 0;
    for root in 0..graph.len() {
        if index[root] != UNSEEN {
            continue;
        }
        let mut calls = vec![(root, graph[root].iter())];
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        open.push(root);
        while let Some((node, laters)) = calls.last_mut() {
            let node = *node;
            if let Some(later) = laters.next() {
                if index[*later] == UNSEEN {
                    index[*later] = next_index;
                    low[*later] = next_index;
                    next_index += 1;
                    open.push(*later);
                    calls.push((*later, graph[*later].iter()));
                } else if component[*later] == UNSEEN {
                    low[node] = low[node].min(index[*later]);
                }
                continue;
            }
            calls.pop();
            if let Some((caller, _)) = calls.last() {
                low[*caller] = low[*caller].min(low[node]);
            }
            if low[node] == index[node] {
                while let Some(member) = open.pop() {
                    component[member] = node;
                    if member == node {
                        break;
                    }
                }
            }
        }
    }
    component
}

/// What takes one height: the two events of a level message, or one event. The bounds of a phase
/// are units without events.
struct Units {
    events: Vec<Vec<u32>>,
    phase: Vec<Option<u32>>,
    key: Vec<i64>,
    graph: Graph,
}

fn units(input: &OrderInput, graph: &Graph, reach: &Reach, level: &[bool]) -> Units {
    let mut unit_of = vec![usize::MAX; graph.len()];
    let mut events = Vec::<Vec<u32>>::new();
    let mut key = Vec::<Option<i64>>::new();
    let mut phase = Vec::<Option<u32>>::new();
    let deepest = |first: Option<u32>, second: Option<u32>| first.max(second);
    for (index, message) in input.messages.iter().enumerate() {
        let rank = 4 * index as i64;
        let ends = [(message.source, rank), (message.target, rank + 2)];
        for (event, key_of_end) in ends {
            let Some(event) = event else { continue };
            let known = unit_of[event as usize];
            if known != usize::MAX {
                phase[known] = deepest(phase[known], message.phase);
                continue;
            }
            unit_of[event as usize] = events.len();
            if level[index] && Some(event) == message.target {
                let unit = unit_of[message.source.expect("a level message has both ends") as usize];
                unit_of[event as usize] = unit;
                events[unit].push(event);
                continue;
            }
            events.push(vec![event]);
            key.push(Some(key_of_end));
            phase.push(message.phase);
        }
    }
    for (node, unit) in unit_of.iter_mut().enumerate() {
        if *unit != usize::MAX {
            continue;
        }
        *unit = events.len();
        key.push(None);
        if node >= input.events.len() {
            events.push(Vec::new());
            phase.push(Some(((node - input.events.len()) / 2) as u32));
            continue;
        }
        events.push(vec![node as u32]);
        // An event without a message is in a phase when the order puts it there: after the start
        // of the phase and before its end.
        phase.push((0..input.phases.len() as u32).rev().find(|phase| {
            reach.precedes(phase_start(input, *phase), node)
                && reach.precedes(node, phase_end(input, *phase))
        }));
    }
    let mut contracted: Graph = vec![BTreeSet::new(); events.len()];
    for (earlier, laters) in graph.iter().enumerate() {
        for later in laters {
            if unit_of[earlier] != unit_of[*later] {
                contracted[unit_of[earlier]].insert(unit_of[*later]);
            }
        }
    }
    let key = settled_keys(&contracted, key);
    Units {
        events,
        phase,
        key,
        graph: contracted,
    }
}

/// An event without a message stands beside the neighbour the model gives it: just before the next
/// message, else just after the last one, else at the end.
fn settled_keys(graph: &Graph, mut key: Vec<Option<i64>>) -> Vec<i64> {
    let sorted = topological(graph, |unit| unit).expect("crossing messages are split before this");
    for unit in sorted.iter().rev() {
        if key[*unit].is_none() {
            let next = graph[*unit].iter().filter_map(|later| key[*later]).min();
            key[*unit] = next.map(|key| key - 1);
        }
    }
    let mut after = vec![None::<i64>; graph.len()];
    for unit in &sorted {
        if key[*unit].is_none() {
            key[*unit] = after[*unit].map(|key| key + 1);
        }
        for later in &graph[*unit] {
            after[*later] = after[*later].max(key[*unit]);
        }
    }
    key.into_iter().map(|key| key.unwrap_or(i64::MAX)).collect()
}

/// The units from top to bottom. A phase stays in one piece when the order allows it.
fn arrange(input: &OrderInput, units: &Units) -> Vec<usize> {
    let mut sequence = Vec::with_capacity(units.events.len());
    arrange_level(
        input,
        units,
        &(0..units.events.len()).collect::<Vec<_>>(),
        None,
        &mut sequence,
    );
    sequence.retain(|unit| !units.events[*unit].is_empty());
    sequence
}

fn arrange_level(
    input: &OrderInput,
    units: &Units,
    members: &[usize],
    owner: Option<u32>,
    sequence: &mut Vec<usize>,
) {
    let child_of = |unit: usize| {
        let mut phase = units.phase[unit]?;
        loop {
            if Some(phase) == owner {
                return None;
            }
            match input.phases[phase as usize] {
                above if above == owner => return Some(phase),
                Some(above) => phase = above,
                None => return None,
            }
        }
    };
    let mut groups = Vec::<(Option<u32>, Vec<usize>)>::new();
    let mut group_of_phase = BTreeMap::new();
    let mut group_of_unit = BTreeMap::new();
    for unit in members {
        let group = match child_of(*unit) {
            Some(phase) => *group_of_phase.entry(phase).or_insert_with(|| {
                groups.push((Some(phase), Vec::new()));
                groups.len() - 1
            }),
            None => {
                groups.push((None, Vec::new()));
                groups.len() - 1
            }
        };
        groups[group].1.push(*unit);
        group_of_unit.insert(*unit, group);
    }
    let mut graph: Graph = vec![BTreeSet::new(); groups.len()];
    for (unit, group) in &group_of_unit {
        for later in &units.graph[*unit] {
            if let Some(later) = group_of_unit.get(later).filter(|later| *later != group) {
                graph[*group].insert(*later);
            }
        }
    }
    let key = |group: usize| {
        groups[group]
            .1
            .iter()
            .filter(|unit| !units.events[**unit].is_empty())
            .map(|unit| units.key[*unit])
            .min()
            .unwrap_or(i64::MIN)
    };
    match topological(&graph, key) {
        Some(sorted) => {
            for group in sorted {
                match &groups[group] {
                    (None, members) => sequence.extend(members),
                    (phase, members) => arrange_level(input, units, members, *phase, sequence),
                }
            }
        }
        // Something outside a phase happens in the middle of it, so the phase has two pieces.
        None => arrange_split(units, members, sequence),
    }
}

fn arrange_split(units: &Units, members: &[usize], sequence: &mut Vec<usize>) {
    let inside = members.iter().copied().collect::<BTreeSet<_>>();
    let mut incoming = members
        .iter()
        .map(|unit| (*unit, 0_usize))
        .collect::<BTreeMap<_, _>>();
    for later in members.iter().flat_map(|unit| &units.graph[*unit]) {
        if let Some(count) = incoming.get_mut(later) {
            *count += 1;
        }
    }
    let mut free = members
        .iter()
        .copied()
        .filter(|unit| incoming[unit] == 0)
        .collect::<Vec<_>>();
    let mut current = None;
    while let Some(position) = (0..free.len()).min_by_key(|position| {
        let unit = free[*position];
        (
            !units.events[unit].is_empty(),
            units.phase[unit] != current,
            units.key[unit],
            unit,
        )
    }) {
        let unit = free.swap_remove(position);
        if !units.events[unit].is_empty() {
            current = units.phase[unit];
        }
        sequence.push(unit);
        for later in units.graph[unit].intersection(&inside) {
            let count = incoming.get_mut(later).expect("a member has a count");
            *count -= 1;
            if *count == 0 {
                free.push(*later);
            }
        }
    }
}

struct Row {
    units: Vec<usize>,
}

fn row_precedes(reach: &Reach, earlier: &Row, later: &Row) -> bool {
    earlier.units.iter().all(|earlier| {
        later
            .units
            .iter()
            .all(|later| reach.precedes(*earlier, *later))
    })
}

/// One row for each unit that is drawn. Two messages that cross leave from one height and arrive
/// at one height when the model does not say which comes first.
fn rows(
    input: &OrderInput,
    units: &Units,
    reach: &Reach,
    crossings: &[Option<usize>],
    sequence: Vec<usize>,
) -> Vec<Row> {
    let end_of_crossing = |unit: usize| {
        let [event] = units.events[unit][..] else {
            return None;
        };
        input
            .messages
            .iter()
            .zip(crossings)
            .find_map(|(message, crossing)| {
                let crossing = (*crossing)?;
                (message.source == Some(event))
                    .then_some((crossing, false))
                    .or_else(|| (message.target == Some(event)).then_some((crossing, true)))
            })
    };
    let lifeline = |unit: usize| input.events[units.events[unit][0] as usize].lifeline;
    let mut rows = Vec::<Row>::new();
    for unit in sequence {
        if !units.events[unit]
            .iter()
            .any(|event| input.events[*event as usize].drawn)
        {
            continue;
        }
        let end = end_of_crossing(unit);
        if let Some(row) = rows.last_mut().filter(|row| {
            end.is_some()
                && row.units.iter().all(|other| {
                    end_of_crossing(*other) == end
                        && lifeline(*other) != lifeline(unit)
                        && units.phase[*other] == units.phase[unit]
                        && !reach.precedes(*other, unit)
                })
        }) {
            row.units.push(unit);
        } else {
            rows.push(Row { units: vec![unit] });
        }
    }
    rows
}

/// The stretches of rows whose order the model leaves open, in whole or in part. Everything above
/// a stretch comes before everything in it.
fn stretches(rows: &[Row], reach: &Reach) -> Vec<OrderStretch> {
    let mut stretches = Vec::new();
    let mut first = 0;
    let mut open_until = 0;
    for index in 0..rows.len() {
        if let Some(last) = (index + 1..rows.len())
            .rev()
            .find(|later| !row_precedes(reach, &rows[index], &rows[*later]))
        {
            open_until = open_until.max(last);
        }
        if open_until > index {
            continue;
        }
        if index > first {
            let unordered = (first..=index).all(|earlier| {
                (earlier + 1..=index)
                    .all(|later| !row_precedes(reach, &rows[earlier], &rows[later]))
            });
            stretches.push(OrderStretch {
                first: first as u32,
                last: index as u32,
                unordered,
            });
        }
        first = index + 1;
        open_until = first;
    }
    stretches
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Events are written `lifeline.number` in the messages and successions below.
    fn input(lifelines: &[u32], messages: &[(u32, u32)], successions: &[(u32, u32)]) -> OrderInput {
        OrderInput {
            events: lifelines
                .iter()
                .map(|lifeline| OrderEvent {
                    lifeline: *lifeline,
                    drawn: true,
                })
                .collect(),
            messages: messages
                .iter()
                .map(|(source, target)| OrderMessage {
                    source: Some(*source),
                    target: Some(*target),
                    phase: None,
                })
                .collect(),
            successions: successions
                .iter()
                .map(|(earlier, later)| (OrderPoint::Event(*earlier), OrderPoint::Event(*later)))
                .collect(),
            phases: Vec::new(),
        }
    }

    /// The events of each row, and whether the model puts it after the row above.
    fn heights(order: &Order) -> Vec<(Vec<u32>, bool)> {
        let after =
            |index: u32, row: &OrderRow| index > 0 && !row.unordered_with.contains(&(index - 1));
        (0..)
            .zip(&order.rows)
            .map(|(index, row)| (row.events.clone(), after(index, row)))
            .collect()
    }

    #[test]
    fn successions_order_messages_against_their_declaration() {
        // Lifelines A (0, 1) and B (2, 3): the reply is declared before the request.
        let order = order(&input(&[0, 0, 1, 1], &[(3, 1), (0, 2)], &[(0, 1), (2, 3)]));
        assert_eq!(heights(&order), [(vec![0, 2], false), (vec![3, 1], true)]);
        assert!(order.stretches.is_empty() && order.contradictions.is_empty());
    }

    #[test]
    fn messages_that_nothing_relates_keep_their_declaration_order_and_say_so() {
        let order = order(&input(&[0, 1, 0, 2], &[(0, 1), (2, 3)], &[]));
        assert_eq!(heights(&order), [(vec![0, 1], false), (vec![2, 3], false)]);
        assert_eq!(
            order.stretches,
            [OrderStretch {
                first: 0,
                last: 1,
                unordered: true
            }]
        );
    }

    #[test]
    fn a_row_lists_every_row_above_that_the_model_does_not_put_before_it() {
        // Lifeline 0 receives twice, in order. The third message stands apart from both.
        let order = order(&input(
            &[0, 0, 1, 2, 3, 4],
            &[(2, 0), (3, 1), (4, 5)],
            &[(0, 1)],
        ));
        let open = order.rows.iter().map(|row| &row.unordered_with[..]);
        assert_eq!(open.collect::<Vec<_>>(), [&[][..], &[], &[0, 1]]);
    }

    #[test]
    fn messages_that_cross_in_transit_are_not_a_contradiction() {
        // A sends (0) then receives (1); B sends (2) then receives (3).
        let order = order(&input(&[0, 0, 1, 1], &[(0, 3), (2, 1)], &[(0, 1), (2, 3)]));
        assert_eq!(heights(&order), [(vec![0, 2], false), (vec![3, 1], true)]);
        assert!(order.contradictions.is_empty());
    }

    #[test]
    fn a_message_with_something_in_between_arrives_lower() {
        // A sends to C directly and also through B, and the long way arrives first.
        let order = order(&input(
            &[0, 0, 1, 1, 2, 2],
            &[(0, 5), (1, 2), (3, 4)],
            &[(0, 1), (2, 3), (4, 5)],
        ));
        assert_eq!(
            heights(&order),
            [
                (vec![0], false),
                (vec![1, 2], true),
                (vec![3, 4], true),
                (vec![5], true)
            ]
        );
    }

    #[test]
    fn the_last_declared_succession_of_a_cycle_is_left_out() {
        let order = order(&input(&[0, 0, 0], &[], &[(0, 1), (1, 2), (2, 0)]));
        assert_eq!(
            heights(&order),
            [(vec![0], false), (vec![1], true), (vec![2], true)]
        );
        assert_eq!(
            order.contradictions,
            [OrderContradiction {
                closing: OrderClosing::Succession(2),
                events: vec![0, 1, 2],
            }]
        );
    }

    #[test]
    fn an_event_that_two_messages_share_has_one_height() {
        let order = order(&input(&[0, 1, 2], &[(0, 1), (0, 2)], &[]));
        assert_eq!(heights(&order), [(vec![0, 1], false), (vec![2], true)]);
    }

    #[test]
    fn a_succession_between_phases_orders_all_their_messages() {
        let mut input = input(&[0, 1, 2, 3], &[(2, 3), (0, 1)], &[]);
        input.phases = vec![None, None];
        input.messages[0].phase = Some(1);
        input.messages[1].phase = Some(0);
        input.successions = vec![(OrderPoint::Phase(0), OrderPoint::Phase(1))];
        let order = order(&input);
        assert_eq!(heights(&order), [(vec![0, 1], false), (vec![2, 3], true)]);
        assert_eq!(
            order.rows.iter().map(|row| row.phase).collect::<Vec<_>>(),
            [Some(0), Some(1)]
        );
    }

    #[test]
    fn a_phase_stays_in_one_piece_unless_the_order_splits_it() {
        // Two messages of the phase, declared around one outside it.
        let mut input = input(&[0, 1, 0, 1, 0, 1], &[(0, 1), (2, 3), (4, 5)], &[]);
        input.phases = vec![None];
        input.messages[0].phase = Some(0);
        input.messages[2].phase = Some(0);
        let phases = |input: &OrderInput| {
            order(input)
                .rows
                .iter()
                .map(|row| row.phase)
                .collect::<Vec<_>>()
        };
        assert_eq!(phases(&input), [Some(0), Some(0), None]);
        input.successions = vec![
            (OrderPoint::Event(1), OrderPoint::Event(3)),
            (OrderPoint::Event(2), OrderPoint::Event(4)),
        ];
        // The order puts the message in the middle, and the phase goes on after it.
        assert_eq!(phases(&input), [Some(0), None, Some(0)]);
    }

    #[test]
    fn a_hidden_event_still_orders_its_neighbours() {
        let mut input = input(&[0, 1, 0, 0, 2], &[(3, 4), (0, 1)], &[(0, 2), (2, 3)]);
        input.events[2].drawn = false;
        assert_eq!(
            heights(&order(&input)),
            [(vec![0, 1], false), (vec![3, 4], true)]
        );
    }
}
