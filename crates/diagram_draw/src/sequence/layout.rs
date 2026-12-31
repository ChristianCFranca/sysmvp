//! Where everything in a sequence stands: a column for each lifeline, a height for each row.
//!
//! The rows arrive in their order. A column is as wide as the names and labels between it and the
//! next one need, so nothing here depends on the size of the page.

use std::collections::BTreeSet;

use super::loops::{
    beside_loop, clear_loops, nest_loops, place_loop_labels, slant_loops, LOOP_GAP, LOOP_WIDTH,
};
use super::order::OrderLines;
use super::{Diagram, Message};
use crate::svg::{estimated_text_width, regular_text_width};

pub(super) const KEYWORD_SIZE: f64 = 10.5;
pub(super) const NAME_SIZE: f64 = 13.0;
pub(super) const TYPE_SIZE: f64 = 11.5;
pub(super) const PORT_SIZE: f64 = 11.0;
pub(super) const MESSAGE_SIZE: f64 = 11.5;
pub(super) const ITEM_SIZE: f64 = 10.5;
pub(super) const EVENT_SIZE: f64 = 10.5;

/// The least distance between two lifelines.
const LANE: f64 = 104.0;
const HEAD_PADDING: f64 = 12.0;
const HEAD_HEIGHT: f64 = 58.0;
/// A head with ports holds their names under its own.
const HEAD_HEIGHT_WITH_PORTS: f64 = 66.0;
pub(super) const PORT_HALF: f64 = 7.0;
/// Room left of everything, and what each arrow that goes past a phase adds to it.
const MARGIN: f64 = 14.0;
pub(super) const PHASE_ARROW_TRACK: f64 = 9.0;
/// Room for the head of an arrow between its line in the margin and the phase.
pub(super) const PHASE_ARROW_REACH: f64 = 5.0;
/// Room for the arrow between two phases.
const PHASE_ARROW: f64 = 12.0;
/// How far the end of a message that takes time is drawn below its start.
const TRANSIT: f64 = 46.0;
pub(super) const PHASE_TITLE: f64 = 22.0;
/// The distance between a line of a two-line label and the next.
pub(super) const LABEL_LINE: f64 = 13.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// Both ends at one height.
    Level,
    Slanted,
    /// From a lifeline to itself.
    Loop,
}

/// Where the label of a message stands against its line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LabelPlace {
    /// Above the line, between neighbouring lifelines.
    Middle,
    /// Under the line between neighbours, when another message comes down to the same row over it.
    UnderMiddle,
    /// Above the start of the line, whose far end other messages cross.
    AboveSource,
    /// Under the end of the line, when another message starts in the same row.
    BelowTarget,
    /// Under the start of a line that goes up, against the order, or that another one comes down on.
    BelowSource,
    BesideLoop,
}

impl LabelPlace {
    pub(super) fn is_above(self) -> bool {
        matches!(self, Self::Middle | Self::AboveSource)
    }
}

pub(super) struct Label {
    pub name: String,
    /// The item it carries (`of Clearance`).
    pub item: String,
    pub two_lines: bool,
    pub width: f64,
    pub place: LabelPlace,
    /// How far it moves away from the line for the labels already there.
    pub lift: f64,
    /// What the bypasses and the loops take of the line, from its source and from its target.
    pub room: [f64; 2],
    /// Whether a loop leaves its first event aslant, and comes back so to its second.
    pub slant: [bool; 2],
    /// The height of the middle of the label of a loop.
    pub middle: f64,
}

impl Label {
    pub(super) fn height(&self) -> f64 {
        if self.two_lines {
            15.0 + LABEL_LINE
        } else {
            15.0
        }
    }
}

/// The name written beside an event.
pub(super) struct EventName {
    pub event: usize,
    /// 1 to the right of the lifeline, -1 to the left.
    pub side: f64,
    /// Down from the height of the event, to stay clear of a line.
    pub drop: f64,
    /// How far from its usual place it stands, on the other side of the bypasses.
    pub away: f64,
}

/// The box a part's lifeline hangs from. It covers the lifelines of its ports.
pub(super) struct Head {
    pub lifeline: usize,
    pub ports: Vec<usize>,
    pub left: f64,
    pub right: f64,
}

pub(super) struct Bar {
    pub phase: usize,
    pub depth: f64,
    pub top: f64,
    pub bottom: f64,
}

pub(super) struct Layout {
    pub lanes: Vec<f64>,
    /// The height of each row, down from the top of the heads.
    pub rows: Vec<f64>,
    pub row_of: Vec<Option<usize>>,
    pub shapes: Vec<Shape>,
    pub lines: OrderLines,
    pub labels: Vec<Label>,
    pub names: Vec<EventName>,
    /// The events of a contradiction.
    pub contradicted: BTreeSet<usize>,
    pub heads: Vec<Head>,
    pub head_height: f64,
    pub bars: Vec<Bar>,
    pub margin: f64,
    pub width: f64,
    pub height: f64,
}

impl Layout {
    pub(super) fn point(&self, diagram: &Diagram, event: usize) -> Option<(f64, f64)> {
        let row = self.row_of[event]?;
        Some((self.lanes[diagram.events[event].lifeline], self.rows[row]))
    }

    /// How far a succession up its own lifeline bends to go round the names and the bypasses.
    pub(super) fn bend(&self, diagram: &Diagram, contradiction: usize) -> f64 {
        bend(diagram, &self.names, &self.lines, contradiction)
    }
}

/// Room that `to` needs to the right of `from`.
struct Need {
    from: usize,
    to: usize,
    width: f64,
}

pub(super) fn event_name(diagram: &Diagram, event: usize) -> String {
    let event = &diagram.events[event];
    match &event.multiplicity {
        Some(multiplicity) => format!("{} {multiplicity}", event.name),
        None => event.name.clone(),
    }
}

pub(super) fn port_name(diagram: &Diagram, lifeline: usize) -> (String, String) {
    let lifeline = &diagram.lifelines[lifeline];
    (
        lifeline.name.clone(),
        lifeline
            .type_name
            .as_ref()
            .map_or_else(String::new, |name| format!(": {name}")),
    )
}

fn event_name_width(diagram: &Diagram, event: usize) -> f64 {
    let keyword = if diagram.events[event].performed {
        "«perform» "
    } else {
        ""
    };
    regular_text_width(
        &format!("{keyword}{}", event_name(diagram, event)),
        EVENT_SIZE,
    ) + 20.0
}

fn bend(diagram: &Diagram, names: &[EventName], lines: &OrderLines, contradiction: usize) -> f64 {
    let contradiction = &diagram.contradictions[contradiction];
    let name_of = |event: usize| names.iter().find(|name| name.event == event);
    let side = |event: usize| name_of(event).map_or(1.0, |name| name.side);
    let source = contradiction
        .succession
        .map(|succession| diagram.successions[succession][0]);
    let start = source.map_or(1.0, side);
    let lifeline = source.map(|source| diagram.events[source].lifeline);
    let bypasses = lines
        .bypasses
        .iter()
        .filter(|bypass| Some(bypass.lifeline) == lifeline && bypass.side == start)
        .map(|bypass| bypass.offset + 14.0)
        .fold(34.0, f64::max);
    let widest = contradiction
        .events
        .iter()
        .filter(|event| side(**event) == start)
        .map(|event| {
            event_name_width(diagram, *event) + name_of(*event).map_or(0.0, |name| name.away) + 6.0
        })
        .fold(bypasses, f64::max);
    start * widest
}

pub(super) fn layout(diagram: &Diagram) -> Layout {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    let mut row_of = vec![None; diagram.events.len()];
    for (index, row) in diagram.rows.iter().enumerate() {
        for event in &row.events {
            row_of[*event] = Some(index);
        }
    }
    let shapes = diagram
        .messages
        .iter()
        .map(|message| {
            let [source, target] = message.ends;
            if lane_of(source) == lane_of(target) {
                Shape::Loop
            } else if row_of[source] == row_of[target] {
                Shape::Level
            } else {
                Shape::Slanted
            }
        })
        .collect::<Vec<_>>();
    let contradicted = diagram
        .contradictions
        .iter()
        .flat_map(|contradiction| contradiction.events.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut labels = labels(diagram, &shapes, &row_of);
    let mut names = event_names(diagram, &shapes, &contradicted);
    let lines = OrderLines::of(diagram, &row_of);
    for name in &mut names {
        let event = name.event;
        name.away = lines.room(&row_of, lane_of(event), name.side, [event; 2]);
    }
    for ((message, shape), label) in diagram.messages.iter().zip(&shapes).zip(&mut labels) {
        let [source, target] = message.ends;
        let side = if lane_of(target) < lane_of(source) {
            -1.0
        } else {
            1.0
        };
        label.room = if *shape == Shape::Loop {
            // It goes round the names of the events between its ends.
            let inside = names
                .iter()
                .filter(|name| name.side > 0.0 && lane_of(name.event) == lane_of(source))
                .filter(|name| {
                    row_of[name.event] > row_of[source] && row_of[name.event] < row_of[target]
                })
                .map(|name| event_name_width(diagram, name.event) + name.away - LOOP_WIDTH);
            let room = lines.room(&row_of, lane_of(source), 1.0, message.ends);
            [inside.fold(room, f64::max), 0.0]
        } else {
            [
                lines.room(&row_of, lane_of(source), side, [source; 2]),
                lines.room(&row_of, lane_of(target), -side, [target; 2]),
            ]
        };
    }
    slant_loops(diagram, &shapes, &lines, &mut labels);
    nest_loops(diagram, &shapes, &row_of, &mut labels);
    clear_loops(diagram, &shapes, &row_of, &mut labels);
    let (heads, head_height) = heads(diagram);

    let margin = MARGIN
        + lines
            .phases
            .iter()
            .filter_map(|arrow| arrow.track)
            .max()
            .map_or(0.0, |track| {
                PHASE_ARROW_TRACK * (track as f64 + 1.0) + PHASE_ARROW_REACH
            });
    let taken = beside_lifelines(diagram, &shapes, &lines, &labels, &names, &row_of);
    let (lanes, width) = lanes(diagram, &shapes, &labels, &taken, &heads, margin);
    lift_labels(diagram, &lanes, &row_of, &mut labels);
    // The names of the ports hang under the heads.
    let has_ports = heads.iter().any(|head| !head.ports.is_empty());
    let top = head_height + if has_ports { 20.0 } else { 10.0 };
    let beside = |message: usize, row: usize| {
        beside_loop(diagram, &shapes, &row_of, &lanes, &labels, message, row)
    };
    let (rows, bars, bottom) = rows(
        diagram, top, &shapes, &lines, &labels, &names, &row_of, &beside,
    );
    place_loop_labels(diagram, &shapes, &row_of, &lanes, &rows, &mut labels);
    Layout {
        lanes,
        rows,
        row_of,
        shapes,
        lines,
        labels,
        names,
        contradicted,
        heads,
        head_height,
        bars,
        margin,
        width,
        height: bottom + 14.0,
    }
}

fn labels(diagram: &Diagram, shapes: &[Shape], row_of: &[Option<usize>]) -> Vec<Label> {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    // Whether the lines of two messages stand over or under each other.
    let overlap = |first: &Message, second: &Message| {
        let [first, second] = [first, second].map(|message| {
            let [source, target] = message.ends.map(lane_of);
            (source.min(target), source.max(target))
        });
        first.0 < second.1 && second.0 < first.1
    };
    // The more lifelines, the more a long label on one line widens the page.
    let one_line = match diagram.lifelines.len() {
        0..=6 => 240.0,
        7..=8 => 165.0,
        _ => 125.0,
    };
    diagram
        .messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            let [source, target] = message.ends;
            let name = match &message.multiplicity {
                Some(multiplicity) => format!("{} {multiplicity}", message.name),
                None => message.name.clone(),
            };
            let item = message
                .item
                .as_ref()
                .map_or_else(String::new, |item| format!("of {item}"));
            let name_width = regular_text_width(&name, MESSAGE_SIZE);
            let item_width = regular_text_width(&item, ITEM_SIZE);
            let whole = name_width + 6.0 + item_width;
            let span = lane_of(source).abs_diff(lane_of(target));
            let room = if span > 1 { 230.0 } else { one_line };
            let both = !name.is_empty() && !item.is_empty();
            let two_lines = both && (shapes[index] != Shape::Level || whole > room);
            let others = || {
                diagram
                    .messages
                    .iter()
                    .enumerate()
                    .filter(|(other, another)| *other != index && overlap(message, another))
            };
            let starts_with_another = || {
                others().any(|(other, another)| {
                    row_of[another.ends[0]] == row_of[source]
                        && (shapes[other] == Shape::Level || other < index)
                })
            };
            let another_comes_down = || {
                others().any(|(other, another)| {
                    shapes[other] == Shape::Slanted
                        && row_of[another.ends[1]] == row_of[target]
                        && row_of[another.ends[0]] < row_of[target]
                })
            };
            let place = match shapes[index] {
                Shape::Loop => LabelPlace::BesideLoop,
                Shape::Level if another_comes_down() && span == 1 => LabelPlace::UnderMiddle,
                Shape::Level if another_comes_down() => LabelPlace::BelowSource,
                Shape::Level if span == 1 => LabelPlace::Middle,
                Shape::Level => LabelPlace::AboveSource,
                Shape::Slanted if row_of[target] < row_of[source] => LabelPlace::BelowSource,
                Shape::Slanted if starts_with_another() => LabelPlace::BelowTarget,
                Shape::Slanted => LabelPlace::AboveSource,
            };
            Label {
                name,
                item,
                two_lines,
                width: if two_lines {
                    name_width.max(item_width)
                } else {
                    whole
                },
                place,
                lift: 0.0,
                room: [0.0; 2],
                slant: [false; 2],
                middle: 0.0,
            }
        })
        .collect()
}

/// Names only where they tell something: at the ends of a line that is not level or of a
/// succession between lifelines, on an event without a message, with a multiplicity, and in a
/// contradiction.
fn event_names(
    diagram: &Diagram,
    shapes: &[Shape],
    contradicted: &BTreeSet<usize>,
) -> Vec<EventName> {
    let events = &diagram.events;
    let between_lifelines = diagram
        .successions
        .iter()
        .filter(|[source, target]| events[*source].lifeline != events[*target].lifeline)
        .collect::<Vec<_>>();
    (0..events.len())
        .filter(|event| diagram.rows.iter().any(|row| row.events.contains(event)))
        .filter_map(|event| {
            let lane = events[event].lifeline;
            let mut taken = Vec::new();
            let mut slanted = false;
            for (message, shape) in diagram.messages.iter().zip(shapes) {
                let [source, target] = message.ends;
                for (end, other) in [(source, target), (target, source)] {
                    if end == event {
                        taken.push(if events[other].lifeline < lane {
                            -1.0
                        } else {
                            1.0
                        });
                        slanted |= *shape != Shape::Level;
                    }
                }
            }
            let ends_succession = between_lifelines.iter().any(|ends| ends.contains(&event));
            let told = taken.is_empty()
                || slanted
                || ends_succession
                || events[event].multiplicity.is_some()
                || contradicted.contains(&event);
            if !told || (events[event].name.is_empty() && !taken.is_empty()) {
                return None;
            }
            // The sides on which a succession leaves and another arrives, one on each side of the
            // height.
            let crowded = |is_right: bool| {
                [0, 1].iter().all(|end| {
                    between_lifelines.iter().any(|ends| {
                        ends[*end] == event && (events[ends[1 - end]].lifeline > lane) == is_right
                    })
                })
            };
            let goes_left = taken.contains(&1.0) || (crowded(true) && !crowded(false));
            // A loop that starts here goes down on the right.
            let starts_loop = diagram
                .messages
                .iter()
                .zip(shapes)
                .any(|(message, shape)| *shape == Shape::Loop && message.ends[0] == event);
            let side = if starts_loop || (goes_left && !taken.contains(&-1.0)) {
                -1.0
            } else {
                1.0
            };
            let mut drop = if taken.contains(&side) { 12.0 } else { 0.0 };
            // A succession that leaves on the side of the name goes down, one that arrives there
            // comes from above.
            let toward = |other: usize| {
                let other = events[other].lifeline;
                (other > lane && side > 0.0) || (other < lane && side < 0.0)
            };
            let leaves = between_lifelines
                .iter()
                .any(|ends| ends[0] == event && toward(ends[1]));
            let arrives = between_lifelines
                .iter()
                .any(|ends| ends[1] == event && toward(ends[0]));
            if leaves && !arrives {
                drop -= 8.0;
            } else if arrives && !leaves {
                drop += 9.0;
            }
            Some(EventName {
                event,
                side,
                drop,
                away: 0.0,
            })
        })
        .collect()
}

fn heads(diagram: &Diagram) -> (Vec<Head>, f64) {
    let mut heads: Vec<Head> = Vec::new();
    for (index, lifeline) in diagram.lifelines.iter().enumerate() {
        match (lifeline.owner, heads.last_mut()) {
            (Some(_), Some(head)) => head.ports.push(index),
            _ => heads.push(Head {
                lifeline: index,
                ports: Vec::new(),
                left: 0.0,
                right: 0.0,
            }),
        }
    }
    for head in &mut heads {
        let lifeline = &diagram.lifelines[head.lifeline];
        let type_name = lifeline
            .type_name
            .as_ref()
            .map_or_else(String::new, |name| format!(": {name}"));
        let half = regular_text_width(&format!("«{}»", lifeline.keyword), KEYWORD_SIZE)
            .max(estimated_text_width(&lifeline.name, NAME_SIZE))
            .max(regular_text_width(&type_name, TYPE_SIZE))
            .max(60.0)
            / 2.0
            + HEAD_PADDING;
        head.left = half;
        head.right = half;
        if let Some(last) = head.ports.last() {
            head.left = half.min(60.0);
            head.right = port_width(diagram, *last) + 14.0;
        }
    }
    let height = if heads.iter().any(|head| !head.ports.is_empty()) {
        HEAD_HEIGHT_WITH_PORTS
    } else {
        HEAD_HEIGHT
    };
    (heads, height)
}

fn port_width(diagram: &Diagram, lifeline: usize) -> f64 {
    let (name, type_name) = port_name(diagram, lifeline);
    14.0 + regular_text_width(&format!("{name} {type_name}"), PORT_SIZE)
}

/// What stands beside a lifeline, between two rows.
struct Taken {
    lane: usize,
    side: f64,
    width: f64,
    from: Option<usize>,
    to: Option<usize>,
}

/// What stands beside the lifelines: names, lines of the order, and messages from a lifeline to
/// itself.
fn beside_lifelines(
    diagram: &Diagram,
    shapes: &[Shape],
    lines: &OrderLines,
    labels: &[Label],
    names: &[EventName],
    row_of: &[Option<usize>],
) -> Vec<Taken> {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    let take = |lane: usize, side: f64, width: f64, events: &[usize]| {
        let rows = || events.iter().filter_map(|event| row_of[*event]);
        Taken {
            lane,
            side,
            width,
            from: rows().min(),
            to: rows().max(),
        }
    };
    let mut taken = Vec::new();
    for name in names {
        let width = event_name_width(diagram, name.event) + name.away;
        taken.push(take(lane_of(name.event), name.side, width, &[name.event]));
    }
    for bypass in &lines.bypasses {
        let events = [bypass.sources.as_slice(), &bypass.targets].concat();
        taken.push(take(
            bypass.lifeline,
            bypass.side,
            bypass.offset + 10.0,
            &events,
        ));
    }
    for (index, contradiction) in diagram.contradictions.iter().enumerate() {
        let Some(succession) = contradiction.succession else {
            continue;
        };
        let ends = diagram.successions[succession];
        if lane_of(ends[0]) == lane_of(ends[1]) {
            let bend = bend(diagram, names, lines, index);
            taken.push(take(lane_of(ends[0]), bend, bend.abs() + 10.0, &ends));
        }
    }
    for ((message, shape), label) in diagram.messages.iter().zip(shapes).zip(labels) {
        if *shape == Shape::Loop {
            let width = LOOP_WIDTH + label.width + label.room[0] + label.room[1] + 24.0;
            taken.push(take(lane_of(message.ends[0]), 1.0, width, &message.ends));
        }
    }
    taken
}

/// The horizontal place of each lifeline, and the width of the drawing.
fn lanes(
    diagram: &Diagram,
    shapes: &[Shape],
    labels: &[Label],
    taken: &[Taken],
    heads: &[Head],
    margin: f64,
) -> (Vec<f64>, f64) {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    let last = diagram.lifelines.len().saturating_sub(1);
    let mut needs = Vec::new();
    // What stands beside one lifeline, without another to hold it on the far side.
    let mut before_first = heads.first().map_or(0.0, |head| head.left);
    let mut after_last = heads.last().map_or(0.0, |head| head.right);
    let mut beside = |needs: &mut Vec<Need>, lane: usize, side: f64, width: f64| {
        if side > 0.0 && lane < last {
            needs.push(Need {
                from: lane,
                to: lane + 1,
                width,
            });
        } else if side < 0.0 && lane > 0 {
            needs.push(Need {
                from: lane - 1,
                to: lane,
                width,
            });
        } else if side > 0.0 {
            after_last = f64::max(after_last, width);
        } else {
            before_first = f64::max(before_first, width);
        }
    };
    for one in taken {
        beside(&mut needs, one.lane, one.side, one.width);
    }
    // At one height, what is on the right of a lifeline and what is on the left of the next both
    // fit.
    for right in taken.iter().filter(|one| one.side > 0.0) {
        for left in taken.iter().filter(|one| one.side < 0.0) {
            if left.lane == right.lane + 1 && left.from <= right.to && right.from <= left.to {
                needs.push(Need {
                    from: right.lane,
                    to: left.lane,
                    width: right.width + left.width,
                });
            }
        }
    }
    for ((message, shape), label) in diagram.messages.iter().zip(shapes).zip(labels) {
        let (source, target) = (lane_of(message.ends[0]), lane_of(message.ends[1]));
        let label_width = label.width + label.room[0] + label.room[1];
        match shape {
            Shape::Loop => {}
            // The line crosses its own height, so its label has half of it.
            Shape::Slanted => needs.push(Need {
                from: source.min(target),
                to: source.max(target),
                width: 2.0 * label_width + 50.0,
            }),
            Shape::Level => needs.push(Need {
                from: source.min(target),
                to: source.max(target),
                width: label_width + 34.0,
            }),
        }
    }
    for (index, head) in heads.iter().enumerate() {
        for (position, port) in head.ports.iter().enumerate() {
            needs.push(Need {
                from: port - 1,
                to: *port,
                width: if position == 0 {
                    90.0
                } else {
                    port_width(diagram, port - 1) + 26.0
                },
            });
        }
        if let Some(before) = index.checked_sub(1).map(|before| &heads[before]) {
            needs.push(Need {
                from: before.ports.last().copied().unwrap_or(before.lifeline),
                to: head.lifeline,
                width: before.right + head.left + 14.0,
            });
        }
    }
    let mut lanes: Vec<f64> = Vec::with_capacity(diagram.lifelines.len());
    for lane in 0..diagram.lifelines.len() {
        let least = match lanes.last() {
            Some(before) => before + LANE,
            None => margin + before_first + 6.0,
        };
        let place = needs
            .iter()
            .filter(|need| need.to == lane)
            .map(|need| lanes[need.from] + need.width)
            .fold(least, f64::max);
        lanes.push(place);
    }
    let width = lanes.last().copied().unwrap_or(margin) + after_last + 22.0;
    (lanes, width)
}

/// Labels on one side of one row that would overlap stand one over the other.
fn lift_labels(diagram: &Diagram, lanes: &[f64], row_of: &[Option<usize>], labels: &mut [Label]) {
    let mut placed: Vec<((usize, bool), f64, f64, f64)> = Vec::new();
    for (message, label) in diagram.messages.iter().zip(labels) {
        let [source, target] = message.ends;
        let end = match label.place {
            LabelPlace::BesideLoop => continue,
            LabelPlace::BelowTarget => target,
            _ => source,
        };
        let Some(row) = row_of[end] else {
            continue;
        };
        let side = (row, label.place.is_above());
        let (left, right) = label_span(diagram, lanes, message, label);
        label.lift = placed
            .iter()
            .filter(|(other, from, to, _)| *other == side && *from < right && left < *to)
            .map(|(_, _, _, end)| *end)
            .fold(0.0, f64::max);
        placed.push((side, left, right, label.lift + label.height()));
    }
}

/// The horizontal extent of the label of a message between two lifelines.
pub(super) fn label_span(
    diagram: &Diagram,
    lanes: &[f64],
    message: &Message,
    label: &Label,
) -> (f64, f64) {
    let [source, target] = message.ends.map(|end| lanes[diagram.events[end].lifeline]);
    let direction = if target < source { -1.0 } else { 1.0 };
    let from = |start: f64, direction: f64| {
        let end = start + direction * label.width;
        (start.min(end), start.max(end))
    };
    match label.place {
        LabelPlace::Middle | LabelPlace::UnderMiddle => {
            // Off the middle, away from the arrowhead and from what the bypasses take.
            let middle =
                (source + target) / 2.0 + direction * ((label.room[0] - label.room[1]) / 2.0 - 3.0);
            (middle - label.width / 2.0, middle + label.width / 2.0)
        }
        LabelPlace::AboveSource | LabelPlace::BelowSource => {
            from(source + direction * (16.0 + label.room[0]), direction)
        }
        LabelPlace::BelowTarget => from(target - direction * (16.0 + label.room[1]), -direction),
        LabelPlace::BesideLoop => from(source + label.room[0] + LOOP_WIDTH + LOOP_GAP, 1.0),
    }
}

/// The height of each row, the phases around them, and where the last one ends. `beside` tells what
/// stands beside the label of a loop at a row.
#[allow(clippy::too_many_arguments)]
fn rows(
    diagram: &Diagram,
    top: f64,
    shapes: &[Shape],
    lines: &OrderLines,
    labels: &[Label],
    names: &[EventName],
    row_of: &[Option<usize>],
    beside: &dyn Fn(usize, usize) -> (f64, f64),
) -> (Vec<f64>, Vec<Bar>, f64) {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    let mut rows: Vec<f64> = Vec::with_capacity(diagram.rows.len());
    let mut bars: Vec<Bar> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut cursor = top;
    let close = |bars: &mut Vec<Bar>, open: &mut Vec<usize>, keep: usize, cursor: &mut f64| {
        if open.len() > keep {
            for bar in open.drain(keep..).rev() {
                bars[bar].bottom = *cursor + 2.0;
                *cursor += 6.0;
            }
            *cursor += 6.0;
        }
    };
    for (index, row) in diagram.rows.iter().enumerate() {
        let mut path = Vec::new();
        let mut phase = row.phase;
        while let Some(inner) = phase {
            path.push(inner);
            phase = diagram.phases[inner].owner;
        }
        path.reverse();
        let same = open
            .iter()
            .zip(&path)
            .take_while(|(bar, phase)| bars[**bar].phase == **phase)
            .count();
        close(&mut bars, &mut open, same, &mut cursor);
        for phase in &path[same..] {
            // The first piece of a phase that comes right after another has the arrow over it.
            let is_first = !bars.iter().any(|bar| bar.phase == *phase);
            let has_arrow = lines
                .phases
                .iter()
                .any(|arrow| arrow.later == *phase && arrow.track.is_none());
            if is_first && has_arrow {
                cursor += PHASE_ARROW;
            }
            open.push(bars.len());
            bars.push(Bar {
                phase: *phase,
                depth: open.len() as f64 - 1.0,
                top: cursor,
                bottom: cursor,
            });
            cursor += PHASE_TITLE + 4.0;
        }

        let mut above: f64 = 13.0;
        let mut below: f64 = 9.0;
        let mut least = f64::NEG_INFINITY;
        for (at, ((message, shape), label)) in
            diagram.messages.iter().zip(shapes).zip(labels).enumerate()
        {
            let [source, target] = message.ends;
            let starts = row_of[source] == Some(index);
            let ends = row_of[target] == Some(index);
            match label.place {
                LabelPlace::Middle | LabelPlace::AboveSource if starts => {
                    above = above.max(label.lift + label.height() + 5.0);
                }
                LabelPlace::UnderMiddle | LabelPlace::BelowSource if starts => {
                    below = below.max(label.lift + label.height() + 8.0);
                }
                LabelPlace::BelowTarget if ends => {
                    below = below.max(label.lift + label.height() + 8.0);
                }
                _ => {}
            }
            if *shape != Shape::Level && (starts || ends) {
                below = below.max(11.0);
            }
            let first = row_of[source].and_then(|row| Some((row, rows.get(row)?)));
            if let Some((first, start)) = first {
                if ends && *shape == Shape::Loop {
                    let taken = beside(at, first).1 + beside(at, index).0;
                    least = least.max(if taken > 0.0 {
                        start + taken + label.height()
                    } else {
                        start + (label.height() + 8.0).max(28.0)
                    });
                } else if ends && *shape == Shape::Slanted {
                    least = least.max(start + TRANSIT);
                }
            }
        }
        let is_target = |event: &usize| {
            diagram
                .successions
                .iter()
                .any(|[source, target]| target == event && lane_of(*source) != lane_of(*target))
        };
        if above > 13.0 && row.events.iter().any(is_target) {
            above += 9.0;
        }
        for name in names.iter().filter(|name| row.events.contains(&name.event)) {
            below = below.max(name.drop + 8.0);
        }
        let place = least.max(cursor + above);
        rows.push(place);
        cursor = place + below;
    }
    close(&mut bars, &mut open, 0, &mut cursor);
    (rows, bars, cursor.max(top + 30.0))
}
