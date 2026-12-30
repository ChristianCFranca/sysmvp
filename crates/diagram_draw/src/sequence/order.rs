//! The order of a sequence: what the product says of it (`follows`), and the lines that draw it on
//! the lifelines. The panel does the same (`view-renderer/src/sequence/order.ts`).

use std::collections::BTreeSet;

use super::Diagram;

/// Which events come before which. Two events have an order exactly when `follows` leads from one
/// to the other. What is in a phase comes after the start of the phase and before its end, and
/// `follows` between two phases goes from the end of one to the start of the other.
struct Order {
    events: usize,
    /// For each event, and then for the start and the end of each phase, what comes after it.
    after: Vec<BTreeSet<usize>>,
}

impl Order {
    /// `with_events` is false for what the phases alone say.
    fn of(diagram: &Diagram, with_events: bool) -> Self {
        let events = diagram.events.len();
        let start = |phase: usize| events + 2 * phase;
        let mut next = vec![Vec::new(); events + 2 * diagram.phases.len()];
        if with_events {
            for (event, mark) in diagram.events.iter().enumerate() {
                for earlier in &mark.follows {
                    next[*earlier].push(event);
                }
            }
        }
        for (index, phase) in diagram.phases.iter().enumerate() {
            next[start(index)].push(start(index) + 1);
            if let Some(owner) = phase.owner {
                next[start(owner)].push(start(index));
                next[start(index) + 1].push(start(owner) + 1);
            }
            for earlier in &phase.follows {
                next[start(*earlier) + 1].push(start(index));
            }
        }
        for row in &diagram.rows {
            let Some(phase) = row.phase else { continue };
            for event in &row.events {
                next[start(phase)].push(*event);
                next[*event].push(start(phase) + 1);
            }
        }
        let after = (0..next.len())
            .map(|node| {
                let mut found = BTreeSet::new();
                let mut pending = vec![node];
                while let Some(node) = pending.pop() {
                    pending.extend(
                        next[node]
                            .iter()
                            .copied()
                            .filter(|later| found.insert(*later)),
                    );
                }
                found
            })
            .collect();
        Self { events, after }
    }

    fn precedes(&self, earlier: usize, later: usize) -> bool {
        self.after[earlier].contains(&later)
    }

    /// Whether everything in the first phase comes before everything in the second.
    fn phase_precedes(&self, earlier: usize, later: usize) -> bool {
        earlier != later
            && self.after[self.events + 2 * earlier + 1].contains(&(self.events + 2 * later))
    }
}

/// The line beside a lifeline that takes an order round the events it does not include.
pub(super) struct Bypass {
    pub lifeline: usize,
    /// -1 on the left of the lifeline, 1 on the right.
    pub side: f64,
    /// How far from the lifeline it runs.
    pub offset: f64,
    /// Each of these events comes before each of the targets. From top to bottom.
    pub sources: Vec<usize>,
    pub targets: Vec<usize>,
}

/// From the bottom of one phase to the top of a later one.
pub(super) struct PhaseArrow {
    pub earlier: usize,
    pub later: usize,
    /// The place in the margin of an arrow that goes past other phases, or `None` between two
    /// neighbours.
    pub track: Option<usize>,
}

/// What draws the order, beside the messages and the successions between lifelines.
pub(super) struct OrderLines {
    /// Neighbours on one lifeline, joined by a solid line.
    pub straight: Vec<[usize; 2]>,
    pub bypasses: Vec<Bypass>,
    /// Between lifelines, where no message and no succession of the model says it.
    pub across: Vec<[usize; 2]>,
    pub phases: Vec<PhaseArrow>,
}

/// From the lifeline to the first bypass, without and with room for the head of an arrow.
const BYPASS: f64 = 13.0;
const BYPASS_PAST_ARROW: f64 = 27.0;
const BYPASS_TRACK: f64 = 10.0;

impl OrderLines {
    pub(super) fn of(diagram: &Diagram, row_of: &[Option<usize>]) -> Self {
        let order = Order::of(diagram, true);
        // What the arrows between the phases already say.
        let by_phases = Order::of(diagram, false);
        let lane_of = |event: usize| diagram.events[event].lifeline;
        let mut drawn = (0..diagram.events.len())
            .filter(|event| row_of[*event].is_some())
            .collect::<Vec<_>>();
        drawn.sort_by_key(|event| (row_of[*event], *event));

        let mut straight = Vec::new();
        for lifeline in 0..diagram.lifelines.len() {
            let on = drawn
                .iter()
                .copied()
                .filter(|event| lane_of(*event) == lifeline)
                .collect::<Vec<_>>();
            straight.extend(on.windows(2).map(|pair| [pair[0], pair[1]]).filter(
                |[earlier, later]| {
                    order.precedes(*earlier, *later) && !by_phases.precedes(*earlier, *later)
                },
            ));
        }
        let told = diagram
            .messages
            .iter()
            .map(|message| message.ends)
            .chain(
                diagram
                    .successions
                    .iter()
                    .copied()
                    .filter(|[source, target]| lane_of(*source) != lane_of(*target)),
            )
            .chain(straight.iter().copied())
            .collect::<BTreeSet<_>>();
        let (beside, across) = drawn
            .iter()
            .flat_map(|later| {
                diagram.events[*later]
                    .follows
                    .iter()
                    .map(|earlier| [*earlier, *later])
            })
            .filter(|ends| !told.contains(ends))
            .partition::<Vec<_>, _>(|[earlier, later]| lane_of(*earlier) == lane_of(*later));
        let arrows = diagram
            .messages
            .iter()
            .map(|message| message.ends)
            .chain(
                diagram
                    .successions
                    .iter()
                    .copied()
                    .filter(|[source, target]| lane_of(*source) != lane_of(*target)),
            )
            .chain(across.iter().copied())
            .collect::<Vec<_>>();
        Self {
            straight,
            bypasses: bypasses(diagram, row_of, &drawn, &arrows, &beside),
            across,
            phases: phase_arrows(diagram, &by_phases),
        }
    }

    /// How far the bypasses reach from the lifeline on one side of it, between the heights of two
    /// of its events.
    pub(super) fn room(
        &self,
        row_of: &[Option<usize>],
        lifeline: usize,
        side: f64,
        [from, to]: [usize; 2],
    ) -> f64 {
        let (Some(from), Some(to)) = (row_of[from], row_of[to]) else {
            return 0.0;
        };
        self.bypasses
            .iter()
            .filter(|bypass| bypass.lifeline == lifeline && bypass.side == side)
            .filter(|bypass| {
                let first = bypass.sources.first().and_then(|event| row_of[*event]);
                let last = bypass.targets.last().and_then(|event| row_of[*event]);
                first <= Some(from.max(to)) && last >= Some(from.min(to))
            })
            .map(|bypass| bypass.offset)
            .fold(0.0, f64::max)
    }
}

/// Events that wait for the same ones share a line. Lines that would overlap run side by side, on
/// the side where fewer arrows leave or arrive.
fn bypasses(
    diagram: &Diagram,
    row_of: &[Option<usize>],
    drawn: &[usize],
    arrows: &[[usize; 2]],
    pairs: &[[usize; 2]],
) -> Vec<Bypass> {
    struct Placed {
        bypass: Bypass,
        from: usize,
        to: usize,
        track: usize,
        has_heads: bool,
    }
    let lane_of = |event: usize| diagram.events[event].lifeline;
    let mut groups: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    for target in drawn {
        let mut sources = pairs
            .iter()
            .filter(|[_, later]| later == target)
            .map(|[earlier, _]| *earlier)
            .collect::<Vec<_>>();
        if sources.is_empty() {
            continue;
        }
        sources.sort_by_key(|event| row_of[*event]);
        match groups.iter_mut().find(|(known, _)| *known == sources) {
            Some((_, targets)) => targets.push(*target),
            None => groups.push((sources, vec![*target])),
        }
    }
    let extent = |sources: &[usize], targets: &[usize]| {
        let first = sources.first().and_then(|event| row_of[*event]);
        let last = targets.last().and_then(|event| row_of[*event]);
        (first.unwrap_or(0), last.unwrap_or(0))
    };
    // The short ones first, so that they are nearer to the lifeline than those that go round them.
    groups.sort_by_key(|(sources, targets)| {
        let (from, to) = extent(sources, targets);
        (lane_of(sources[0]), to.saturating_sub(from), from)
    });
    let mut placed: Vec<Placed> = Vec::new();
    for (sources, targets) in groups {
        let lifeline = lane_of(sources[0]);
        let (from, to) = extent(&sources, &targets);
        let is_inside = |event: usize| {
            lane_of(event) == lifeline && row_of[event].is_some_and(|row| from <= row && row <= to)
        };
        let choices = [-1.0, 1.0].map(|side| {
            let mut ends = 0;
            let mut has_heads = false;
            for [source, target] in arrows.iter().copied() {
                let touches = |event: usize, other: usize| {
                    is_inside(event) && (lane_of(other) < lifeline) == (side < 0.0)
                };
                let arrives = touches(target, source);
                ends += usize::from(arrives || touches(source, target));
                has_heads |= arrives;
            }
            let beside = placed
                .iter()
                .filter(|other| other.bypass.lifeline == lifeline && other.bypass.side == side)
                .filter(|other| other.from <= to && from <= other.to)
                .collect::<Vec<_>>();
            let track = (0..)
                .find(|track| !beside.iter().any(|other| other.track == *track))
                .unwrap_or(0);
            // Two that overlap in part cross, which is harder to read than a message that passes.
            let crossed = beside
                .iter()
                .filter(|other| {
                    (other.from < from && from < other.to && other.to < to)
                        || (from < other.from && other.from < to && to < other.to)
                })
                .count();
            let price = 2 * ends + 3 * track + 5 * crossed;
            (price, side, track, has_heads)
        });
        let (_, side, track, has_heads) = if choices[0].0 <= choices[1].0 {
            choices[0]
        } else {
            choices[1]
        };
        placed.push(Placed {
            bypass: Bypass {
                lifeline,
                side,
                offset: 0.0,
                sources,
                targets,
            },
            from,
            to,
            track,
            has_heads,
        });
    }
    let past_arrows = placed
        .iter()
        .filter(|placed| placed.has_heads)
        .map(|placed| (placed.bypass.lifeline, placed.bypass.side))
        .collect::<Vec<_>>();
    placed
        .into_iter()
        .map(|Placed { bypass, track, .. }| {
            let first = if past_arrows.contains(&(bypass.lifeline, bypass.side)) {
                BYPASS_PAST_ARROW
            } else {
                BYPASS
            };
            Bypass {
                offset: first + BYPASS_TRACK * track as f64,
                ..bypass
            }
        })
        .collect()
}

/// The arrows between the phases that are drawn. One that goes past another phase runs in the
/// margin, so that it does not seem to pass through it.
fn phase_arrows(diagram: &Diagram, order: &Order) -> Vec<PhaseArrow> {
    let extent = |wanted: usize| {
        let mut inside = (0..diagram.rows.len()).filter(|row| {
            let mut phase = diagram.rows[*row].phase;
            while let Some(inner) = phase {
                if inner == wanted {
                    return true;
                }
                phase = diagram.phases[inner].owner;
            }
            false
        });
        let first = inside.next()?;
        Some((first, inside.next_back().unwrap_or(first)))
    };
    // A phase can have nothing to draw, and still be between two others.
    let drawn = (0..diagram.phases.len())
        .filter_map(|phase| Some((phase, extent(phase)?)))
        .collect::<Vec<_>>();
    let precedes = |earlier: usize, later: usize| {
        diagram.phases[earlier].owner == diagram.phases[later].owner
            && order.phase_precedes(earlier, later)
    };
    let mut taken: Vec<(usize, usize, usize)> = Vec::new();
    let mut arrows = Vec::new();
    for (later, (to, _)) in &drawn {
        for (earlier, (_, from)) in &drawn {
            let has_between = drawn
                .iter()
                .any(|(between, _)| precedes(*earlier, *between) && precedes(*between, *later));
            if !precedes(*earlier, *later) || has_between {
                continue;
            }
            let track = (*to != from + 1).then(|| {
                let track = (0..)
                    .find(|track| {
                        !taken.iter().any(|(first, last, other)| {
                            other == track && first <= to && from <= last
                        })
                    })
                    .unwrap_or(0);
                taken.push((*from, *to, track));
                track
            });
            arrows.push(PhaseArrow {
                earlier: *earlier,
                later: *later,
                track,
            });
        }
    }
    arrows
}
