//! The order a sequence view shows: only what the model states.
//!
//! A message states that its source event happens before its target event (SysML 9.2.9.2.3), and a
//! succession that one occurrence ends before the next one starts (7.13.5). Both are partial: two
//! events that nothing relates have no order, and the drawing says so instead of inventing one.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// An end of a succession: an event, a phase of the interaction (a `timeslice`), or an occurrence
/// that the drawing leaves out, which still orders what comes before it with what comes after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum OrderPoint {
    Event(u32),
    Phase(u32),
    Hidden(u32),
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
    /// The occurrences left out of the drawing: whether each one happens. What comes before one
    /// that may not happen is not before what comes after it.
    pub hidden: Vec<bool>,
    /// What happens during a phase or a hidden occurrence, besides the messages: first the one
    /// inside, then the one around it.
    pub during: Vec<(OrderPoint, OrderPoint)>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct OrderRow {
    pub events: Vec<u32>,
    pub phase: Option<u32>,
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
    /// What the cycle goes through, from what the statement puts later to what it puts earlier.
    pub cycle: Vec<OrderPoint>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Order {
    pub rows: Vec<OrderRow>,
    /// The phases that each phase comes right after, among those of one owner.
    pub phase_follows: Vec<Vec<u32>>,
    /// The drawn events that each event comes right after, without what `phase_follows` says.
    pub event_follows: Vec<Vec<u32>>,
    pub contradictions: Vec<OrderContradiction>,
}

pub(super) fn order(input: &OrderInput) -> Order {
    let (graph, contradictions) = precedence(input);
    let graph = without_hidden(graph, hidden_start(input, 0));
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
    let rows = rows(input, &units, &reach, &crossings, sequence)
        .iter()
        .map(|row| OrderRow {
            events: row
                .iter()
                .flat_map(|unit| units.events[*unit].iter().copied())
                .filter(|event| input.events[*event as usize].drawn)
                .collect(),
            phase: units.phase[row[0]],
        })
        .collect::<Vec<_>>();
    let phase_follows = phase_follows(input, &events);
    Order {
        event_follows: event_follows(input, &events, &rows),
        phase_follows,
        rows,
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

fn hidden_start(input: &OrderInput, hidden: u32) -> usize {
    phase_start(input, input.phases.len() as u32) + 2 * hidden as usize
}

/// Where a point starts and where it ends. An event is one node.
fn bounds(input: &OrderInput, point: OrderPoint) -> (usize, usize) {
    match point {
        OrderPoint::Event(event) => (event as usize, event as usize),
        OrderPoint::Phase(phase) => (phase_start(input, phase), phase_end(input, phase)),
        OrderPoint::Hidden(hidden) => {
            let start = hidden_start(input, hidden);
            (start, start + 1)
        }
    }
}

/// What a node is an end of.
fn point_at(input: &OrderInput, node: usize) -> OrderPoint {
    let (phases, hidden) = (phase_start(input, 0), hidden_start(input, 0));
    if node < phases {
        OrderPoint::Event(node as u32)
    } else if node < hidden {
        OrderPoint::Phase(((node - phases) / 2) as u32)
    } else {
        OrderPoint::Hidden(((node - hidden) / 2) as u32)
    }
}

/// The same order between the nodes before `first_hidden`, without the others.
fn without_hidden(mut graph: Graph, first_hidden: usize) -> Graph {
    if graph.len() == first_hidden {
        return graph;
    }
    let sorted = topological(&graph, |node| node).expect("cycles are cut before this");
    for node in sorted.into_iter().rev() {
        for hidden in graph[node].split_off(&first_hidden) {
            // What a hidden node leads to is settled: it comes later in the order.
            let beyond = graph[hidden].clone();
            graph[node].extend(beyond);
        }
    }
    graph.truncate(first_hidden);
    graph
}

fn precedence(input: &OrderInput) -> (Graph, Vec<OrderContradiction>) {
    let nodes = hidden_start(input, input.hidden.len() as u32);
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
    for (hidden, happens) in input.hidden.iter().enumerate() {
        if *happens {
            structure.push(bounds(input, OrderPoint::Hidden(hidden as u32)));
        }
    }
    for (inside, around) in &input.during {
        let (inside, around) = (bounds(input, *inside), bounds(input, *around));
        structure.push((around.0, inside.0));
        structure.push((inside.1, around.1));
    }
    for (index, (earlier, later)) in input.successions.iter().enumerate() {
        let (_, earlier) = bounds(input, *earlier);
        let (later, _) = bounds(input, *later);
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
            Some(path) => {
                let mut cycle = path
                    .into_iter()
                    .map(|node| point_at(input, node))
                    .collect::<Vec<_>>();
                cycle.dedup();
                contradictions.push(OrderContradiction { closing, cycle });
            }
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

/// The phases that an event is in: the order puts it after their start and before their end.
fn phases_of<'a>(
    input: &'a OrderInput,
    reach: &'a Reach,
    event: usize,
) -> impl DoubleEndedIterator<Item = u32> + 'a {
    (0..input.phases.len() as u32).filter(move |phase| {
        reach.precedes(phase_start(input, *phase), event)
            && reach.precedes(event, phase_end(input, *phase))
    })
}

/// The messages whose two events can share a height: nothing happens between them, no other message
/// already holds one of them at its own height, and they are in the same phases. An event of two
/// messages can be in a phase that the other end of one of them is not in.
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
                && !held.contains(&target)
                && phases_of(input, reach, source as usize).eq(phases_of(
                    input,
                    reach,
                    target as usize,
                ));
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
    // A phase comes after the one that contains it, so the last one is the innermost.
    let phase_of = |event: usize| phases_of(input, reach, event).next_back();
    for (index, message) in input.messages.iter().enumerate() {
        let rank = 4 * index as i64;
        let ends = [(message.source, rank), (message.target, rank + 2)];
        for (event, key_of_end) in ends {
            let Some(event) = event else { continue };
            if unit_of[event as usize] != usize::MAX {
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
            phase.push(phase_of(event as usize));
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
        phase.push(phase_of(node));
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

/// The units of each row: one for each unit that is drawn. Two messages that cross leave from one
/// height and arrive at one height when the model does not say which comes first.
fn rows(
    input: &OrderInput,
    units: &Units,
    reach: &Reach,
    crossings: &[Option<usize>],
    sequence: Vec<usize>,
) -> Vec<Vec<usize>> {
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
    let mut rows = Vec::<Vec<usize>>::new();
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
                && row.iter().all(|other| {
                    end_of_crossing(*other) == end
                        && lifeline(*other) != lifeline(unit)
                        && units.phase[*other] == units.phase[unit]
                        && !reach.precedes(*other, unit)
                })
        }) {
            row.push(unit);
        } else {
            rows.push(vec![unit]);
        }
    }
    rows
}

/// Whether everything in one phase comes before everything in the other. Only phases with the same
/// owner are compared: the order of the others shows between their events.
fn phase_precedes(input: &OrderInput, reach: &Reach, earlier: u32, later: u32) -> bool {
    input.phases[earlier as usize] == input.phases[later as usize]
        && reach.precedes(phase_end(input, earlier), phase_start(input, later))
}

fn phase_follows(input: &OrderInput, reach: &Reach) -> Vec<Vec<u32>> {
    let phases = 0..input.phases.len() as u32;
    let precedes = |earlier, later| phase_precedes(input, reach, earlier, later);
    phases
        .clone()
        .map(|later| {
            phases
                .clone()
                .filter(|earlier| {
                    precedes(*earlier, later)
                        && !phases
                            .clone()
                            .any(|between| precedes(*earlier, between) && precedes(between, later))
                })
                .collect()
        })
        .collect()
}

/// The order between the drawn events with nothing said twice: an event follows only those with no
/// other drawn event between the two, and none that the order of their phases already puts before
/// it. What an event that is not drawn orders stays in the order of its neighbours.
fn event_follows(input: &OrderInput, reach: &Reach, rows: &[OrderRow]) -> Vec<Vec<u32>> {
    let mut phases_around = vec![Vec::new(); input.events.len()];
    for row in rows {
        let mut around = Vec::new();
        let mut phase = row.phase;
        while let Some(inner) = phase {
            around.push(inner);
            phase = input.phases[inner as usize];
        }
        for event in &row.events {
            phases_around[*event as usize].clone_from(&around);
        }
    }
    let told_by_phases = |earlier: usize, later: usize| {
        phases_around[earlier].iter().any(|before| {
            phases_around[later]
                .iter()
                .any(|after| phase_precedes(input, reach, *before, *after))
        })
    };
    let drawn = (0..input.events.len())
        .filter(|event| input.events[*event].drawn)
        .collect::<Vec<_>>();
    let mut follows = vec![Vec::new(); input.events.len()];
    for earlier in &drawn {
        let laters = drawn
            .iter()
            .copied()
            .filter(|later| reach.precedes(*earlier, *later))
            .collect::<Vec<_>>();
        for later in &laters {
            let has_between = laters
                .iter()
                .any(|between| reach.precedes(*between, *later));
            if !has_between && !told_by_phases(*earlier, *later) {
                follows[*later].push(*earlier as u32);
            }
        }
    }
    follows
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
            ..OrderInput::default()
        }
    }

    fn heights(order: &Order) -> Vec<Vec<u32>> {
        order.rows.iter().map(|row| row.events.clone()).collect()
    }

    #[test]
    fn successions_order_messages_against_their_declaration() {
        // Lifelines A (0, 1) and B (2, 3): the reply is declared before the request.
        let order = order(&input(&[0, 0, 1, 1], &[(3, 1), (0, 2)], &[(0, 1), (2, 3)]));
        assert_eq!(heights(&order), [vec![0, 2], vec![3, 1]]);
        assert_eq!(order.event_follows, [vec![], vec![3], vec![0], vec![2]]);
        assert!(order.contradictions.is_empty());
    }

    #[test]
    fn messages_that_nothing_relates_keep_their_declaration_order_and_say_so() {
        let order = order(&input(&[0, 1, 0, 2], &[(0, 1), (2, 3)], &[]));
        assert_eq!(heights(&order), [vec![0, 1], vec![2, 3]]);
        assert_eq!(order.event_follows, [vec![], vec![0], vec![], vec![2]]);
    }

    #[test]
    fn a_free_event_between_two_others_does_not_hide_their_order() {
        // Lifeline 0 has events 0 and 2 in order; event 1 of the same lifeline is free.
        let order = order(&input(&[0, 0, 0], &[], &[(0, 2)]));
        assert_eq!(order.event_follows, [vec![], vec![], vec![0]]);
    }

    #[test]
    fn an_event_follows_only_what_nothing_else_already_puts_before_it() {
        let order = order(&input(&[0, 0, 0], &[], &[(0, 1), (1, 2), (0, 2)]));
        assert_eq!(order.event_follows, [vec![], vec![0], vec![1]]);
    }

    #[test]
    fn the_two_ends_of_a_level_message_keep_their_own_order() {
        // Event 2 comes after the sending (0) and not after the arrival (1).
        let order = order(&input(&[0, 1, 0], &[(0, 1)], &[(0, 2)]));
        assert_eq!(order.event_follows, [vec![], vec![0], vec![0]]);
    }

    #[test]
    fn messages_that_cross_in_transit_are_not_a_contradiction() {
        // A sends (0) then receives (1); B sends (2) then receives (3).
        let order = order(&input(&[0, 0, 1, 1], &[(0, 3), (2, 1)], &[(0, 1), (2, 3)]));
        assert_eq!(heights(&order), [vec![0, 2], vec![3, 1]]);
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
        assert_eq!(heights(&order), [vec![0], vec![1, 2], vec![3, 4], vec![5]]);
    }

    #[test]
    fn the_last_declared_succession_of_a_cycle_is_left_out() {
        let order = order(&input(&[0, 0, 0], &[], &[(0, 1), (1, 2), (2, 0)]));
        assert_eq!(heights(&order), [vec![0], vec![1], vec![2]]);
        assert_eq!(
            order.contradictions,
            [OrderContradiction {
                closing: OrderClosing::Succession(2),
                cycle: [0, 1, 2].map(OrderPoint::Event).to_vec(),
            }]
        );
    }

    #[test]
    fn an_event_that_two_messages_share_has_one_height() {
        let order = order(&input(&[0, 1, 2], &[(0, 1), (0, 2)], &[]));
        assert_eq!(heights(&order), [vec![0, 1], vec![2]]);
    }

    #[test]
    fn a_succession_between_phases_orders_all_their_messages() {
        let mut input = input(&[0, 1, 2, 3], &[(2, 3), (0, 1)], &[]);
        input.phases = vec![None, None];
        input.messages[0].phase = Some(1);
        input.messages[1].phase = Some(0);
        input.successions = vec![(OrderPoint::Phase(0), OrderPoint::Phase(1))];
        let order = order(&input);
        assert_eq!(heights(&order), [vec![0, 1], vec![2, 3]]);
        assert_eq!(
            order.rows.iter().map(|row| row.phase).collect::<Vec<_>>(),
            [Some(0), Some(1)]
        );
        // The phases say it once, for all their events.
        assert_eq!(order.phase_follows, [vec![], vec![0]]);
        assert_eq!(order.event_follows, [vec![], vec![0], vec![], vec![2]]);
    }

    #[test]
    fn an_event_between_two_phases_follows_the_last_events_of_the_first() {
        let mut input = input(&[0, 1, 0, 0, 1], &[(0, 1), (3, 4)], &[]);
        input.phases = vec![None, None];
        input.messages[0].phase = Some(0);
        input.messages[1].phase = Some(1);
        input.successions = vec![
            (OrderPoint::Phase(0), OrderPoint::Event(2)),
            (OrderPoint::Event(2), OrderPoint::Phase(1)),
        ];
        let order = order(&input);
        assert_eq!(order.phase_follows, [vec![], vec![0]]);
        assert_eq!(
            order.event_follows,
            [vec![], vec![0], vec![1], vec![2], vec![3]]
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
        assert_eq!(order(&input).event_follows[3], [0]);
        assert_eq!(heights(&order(&input)), [vec![0, 1], vec![3, 4]]);
    }

    /// Which node leads to which, node by node: slow, and nothing like how the order is worked out.
    fn closure(nodes: usize, steps: &[(usize, usize)]) -> Vec<Vec<bool>> {
        let mut leads = vec![vec![false; nodes]; nodes];
        for (earlier, later) in steps {
            leads[*earlier][*later] = true;
        }
        for between in 0..nodes {
            for earlier in 0..nodes {
                for later in 0..nodes {
                    leads[earlier][later] |= leads[earlier][between] && leads[between][later];
                }
            }
        }
        leads
    }

    /// The steps that hold because an event or a phase is in a phase. The hidden occurrences are
    /// numbered after the phases.
    fn containment(
        input: &OrderInput,
        inside: impl Iterator<Item = (u32, u32)>,
    ) -> Vec<(usize, usize)> {
        let start = |phase: u32| input.events.len() + 2 * phase as usize;
        let mut steps = Vec::new();
        for (event, phase) in inside {
            steps.extend([
                (start(phase), event as usize),
                (event as usize, start(phase) + 1),
            ]);
        }
        for (phase, owner) in (0..).zip(&input.phases) {
            steps.push((start(phase), start(phase) + 1));
            if let Some(owner) = owner {
                steps.extend([
                    (start(*owner), start(phase)),
                    (start(phase) + 1, start(*owner) + 1),
                ]);
            }
        }
        steps
    }

    #[test]
    fn what_is_published_says_the_whole_order_and_nothing_else() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut below = |limit: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % limit.max(1) as u64) as usize
        };
        let (mut ordered, mut free) = (0, 0);
        for _ in 0..400 {
            let events = 2 + below(14);
            let phases = below(4);
            // Every statement goes from a lower to a higher rank, so none contradicts another.
            let mut input = OrderInput {
                events: (0..events)
                    .map(|_| OrderEvent {
                        lifeline: below(4) as u32,
                        drawn: true,
                    })
                    .collect(),
                phases: (0..phases)
                    .map(|phase| (phase > 0 && below(3) == 0).then(|| below(phase) as u32))
                    .collect(),
                ..OrderInput::default()
            };
            // Two messages can have an event in common, also when they are in different phases.
            let mut has_message = vec![false; events];
            for _ in 0..below(events) {
                let source = below(events - 1);
                let target = source + 1 + below(events - source - 1);
                has_message[source] = true;
                has_message[target] = true;
                input.messages.push(OrderMessage {
                    source: Some(source as u32),
                    target: Some(target as u32),
                    phase: (phases > 0 && below(2) == 0).then(|| below(phases) as u32),
                });
            }
            input.hidden = (0..below(4)).map(|_| below(3) > 0).collect();
            for hidden in 0..input.hidden.len() as u32 {
                let cut = 1 + below(events - 1);
                let point = OrderPoint::Hidden(hidden);
                for _ in 0..below(3) {
                    let (earlier, later) = (below(cut), cut + below(events - cut));
                    input.successions.extend([
                        (OrderPoint::Event(earlier as u32), point),
                        (point, OrderPoint::Event(later as u32)),
                    ]);
                }
                if below(3) == 0 {
                    let inside = OrderPoint::Event(below(events) as u32);
                    input.during.push((inside, point));
                }
                if phases > 0 && below(3) == 0 {
                    let phase = OrderPoint::Phase(below(phases) as u32);
                    input.during.push((point, phase));
                }
            }
            for _ in 0..below(2 * events) {
                let earlier = below(events - 1);
                let later = earlier + 1 + below(events - earlier - 1);
                input.successions.push((
                    OrderPoint::Event(earlier as u32),
                    OrderPoint::Event(later as u32),
                ));
            }
            if phases > 1 && below(2) == 0 {
                input
                    .successions
                    .push((OrderPoint::Phase(0), OrderPoint::Phase(1)));
            }
            for (event, has_message) in has_message.iter().enumerate() {
                input.events[event].drawn = *has_message || below(4) > 0;
            }
            let order = order(&input);
            if !order.contradictions.is_empty() {
                continue;
            }

            let start = |phase: u32| events + 2 * phase as usize;
            let nodes = events + 2 * (phases + input.hidden.len());
            let bounds = |point: OrderPoint| match point {
                OrderPoint::Event(event) => (event as usize, event as usize),
                OrderPoint::Phase(phase) => (start(phase), start(phase) + 1),
                OrderPoint::Hidden(hidden) => {
                    let start = start(phases as u32 + hidden);
                    (start, start + 1)
                }
            };
            let mut stated = containment(
                &input,
                input.messages.iter().flat_map(|message| {
                    [message.source, message.target]
                        .into_iter()
                        .flatten()
                        .zip([message.phase; 2])
                        .filter_map(|(event, phase)| Some((event, phase?)))
                }),
            );
            stated.extend(
                input.messages.iter().filter_map(|message| {
                    Some((message.source? as usize, message.target? as usize))
                }),
            );
            stated.extend(
                input
                    .successions
                    .iter()
                    .map(|(earlier, later)| (bounds(*earlier).1, bounds(*later).0)),
            );
            stated.extend(
                (0..)
                    .zip(&input.hidden)
                    .filter(|(_, happens)| **happens)
                    .map(|(hidden, _)| bounds(OrderPoint::Hidden(hidden))),
            );
            for (inside, around) in &input.during {
                let (inside, around) = (bounds(*inside), bounds(*around));
                stated.extend([(around.0, inside.0), (inside.1, around.1)]);
            }
            let mut published = containment(
                &input,
                order.rows.iter().flat_map(|row| {
                    row.events
                        .iter()
                        .filter_map(|event| Some((*event, row.phase?)))
                }),
            );
            for (later, follows) in order.event_follows.iter().enumerate() {
                published.extend(follows.iter().map(|earlier| (*earlier as usize, later)));
            }
            for (later, follows) in (0..).zip(&order.phase_follows) {
                published.extend(
                    follows
                        .iter()
                        .map(|earlier| (start(*earlier) + 1, start(later))),
                );
            }
            let (stated, published) = (closure(nodes, &stated), closure(nodes, &published));
            let row_of = |event: usize| {
                order
                    .rows
                    .iter()
                    .position(|row| row.events.contains(&(event as u32)))
            };
            for earlier in 0..events {
                for later in 0..events {
                    if !input.events[earlier].drawn || !input.events[later].drawn {
                        continue;
                    }
                    assert_eq!(
                        published[earlier][later], stated[earlier][later],
                        "{earlier} before {later} in {input:?}"
                    );
                    if stated[earlier][later] {
                        ordered += 1;
                        assert!(row_of(earlier) <= row_of(later), "time runs down");
                    } else if !stated[later][earlier] {
                        free += 1;
                    }
                }
            }
        }
        assert!(ordered > 2000 && free > 2000, "{ordered} {free}");
    }
}
