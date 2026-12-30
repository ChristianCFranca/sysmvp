//! The messages from a lifeline to itself. Each is a line that leaves its lifeline to the right,
//! goes down and comes back, so it must keep clear of the other messages at its two events.

use std::collections::BTreeSet;

use super::layout::{label_span, Label, LabelPlace, Shape};
use super::order::OrderLines;
use super::Diagram;

pub(super) const LOOP_WIDTH: f64 = 30.0;
/// From the line of a loop to its label, and from there to the line of a loop around it.
pub(super) const LOOP_GAP: f64 = 8.0;
/// A loop leaves an event aslant, or comes back to it so, when something else is there too.
pub(super) const START_SLANT: (f64, f64) = (10.0, 12.0);
pub(super) const END_SLANT: (f64, f64) = (17.0, 22.0);

struct Loop {
    message: usize,
    lane: usize,
    /// Its highest and its lowest row.
    top: usize,
    bottom: usize,
}

fn loops(diagram: &Diagram, shapes: &[Shape], row_of: &[Option<usize>]) -> Vec<Loop> {
    diagram
        .messages
        .iter()
        .zip(shapes)
        .enumerate()
        .filter(|(_, (_, shape))| **shape == Shape::Loop)
        .filter_map(|(index, (message, _))| {
            let [source, target] = message.ends;
            let (from, to) = (row_of[source]?, row_of[target]?);
            Some(Loop {
                message: index,
                lane: diagram.events[source].lifeline,
                top: from.min(to),
                bottom: from.max(to),
            })
        })
        .collect()
}

/// Whether each loop starts and ends aslant. Level with the event, its line would lie on that of
/// another message there, and one arrowhead on the other line.
pub(super) fn slant_loops(
    diagram: &Diagram,
    shapes: &[Shape],
    lines: &OrderLines,
    labels: &mut [Label],
) {
    let lane_of = |event: usize| diagram.events[event].lifeline;
    // What each event has on its right: level lines, what leaves downwards, what arrives.
    let mut level = BTreeSet::new();
    let mut leaves = BTreeSet::new();
    let mut arrives = BTreeSet::new();
    let mut starts = BTreeSet::new();
    let mut ends = BTreeSet::new();
    let mut aside = Vec::new();
    for (message, shape) in diagram.messages.iter().zip(shapes) {
        let [source, target] = message.ends;
        match shape {
            Shape::Loop => {
                starts.insert(source);
                ends.insert(target);
            }
            Shape::Level if lane_of(source) < lane_of(target) => {
                level.insert(source);
            }
            Shape::Level => {
                level.insert(target);
            }
            Shape::Slanted => aside.push(message.ends),
        }
    }
    aside.extend(diagram.successions.iter().chain(&lines.across));
    for [source, target] in aside {
        if lane_of(source) < lane_of(target) {
            leaves.insert(source);
        } else if lane_of(target) < lane_of(source) {
            arrives.insert(target);
        }
    }
    for ((message, shape), label) in diagram.messages.iter().zip(shapes).zip(labels) {
        if *shape == Shape::Loop {
            let [source, target] = message.ends;
            label.slant = [
                [&level, &arrives, &ends]
                    .iter()
                    .any(|taken| taken.contains(&source)),
                [&level, &arrives, &leaves, &starts]
                    .iter()
                    .any(|taken| taken.contains(&target)),
            ];
        }
    }
}

/// Two loops of one lifeline at the same heights: the longer one goes round the other and its
/// label.
pub(super) fn nest_loops(
    diagram: &Diagram,
    shapes: &[Shape],
    row_of: &[Option<usize>],
    labels: &mut [Label],
) {
    let mut loops = loops(diagram, shapes, row_of);
    loops.sort_by_key(|one| one.bottom - one.top);
    for (position, one) in loops.iter().enumerate() {
        for inner in &loops[..position] {
            if inner.lane == one.lane && inner.bottom > one.top && one.bottom > inner.top {
                let inner = &labels[inner.message];
                let around = inner.room[0] + LOOP_GAP + inner.width + LOOP_GAP;
                labels[one.message].room[0] = labels[one.message].room[0].max(around);
            }
        }
    }
}

/// The labels of the other messages stand to the right of the loops they would lie on.
pub(super) fn clear_loops(
    diagram: &Diagram,
    shapes: &[Shape],
    row_of: &[Option<usize>],
    labels: &mut [Label],
) {
    let loops = loops(diagram, shapes, row_of);
    let lane_of = |event: usize| diagram.events[event].lifeline;
    for (index, message) in diagram.messages.iter().enumerate() {
        let left = usize::from(lane_of(message.ends[0]) > lane_of(message.ends[1]));
        let label = &labels[index];
        // Of a line that is not level, the label is at one end only.
        let label_end = usize::from(label.place == LabelPlace::BelowTarget);
        if shapes[index] == Shape::Loop || (shapes[index] == Shape::Slanted && label_end != left) {
            continue;
        }
        let [Some(_), Some(_)] = message.ends.map(|event| row_of[event]) else {
            continue;
        };
        let Some(row) = row_of[message.ends[left]] else {
            continue;
        };
        let is_above = label.place.is_above();
        let room = loops
            .iter()
            .filter(|one| one.lane == lane_of(message.ends[left]))
            .filter(|one| {
                if is_above {
                    one.top < row && row <= one.bottom
                } else {
                    one.top <= row && row < one.bottom
                }
            })
            .map(|one| labels[one.message].room[0] + LOOP_WIDTH)
            .fold(label.room[left], f64::max);
        labels[index].room[left] = room;
    }
}

/// How far the slants of a loop reach down from its highest row, and up from its lowest.
fn slants(
    diagram: &Diagram,
    row_of: &[Option<usize>],
    labels: &[Label],
    index: usize,
) -> (f64, f64) {
    let [start, end] = labels[index].slant;
    let start = if start { START_SLANT.1 } else { 0.0 };
    let end = if end { END_SLANT.1 } else { 0.0 };
    let [source, target] = diagram.messages[index].ends;
    if row_of[source] <= row_of[target] {
        (start, end)
    } else {
        (end, start)
    }
}

/// What stands at the height of a row beside the label of a loop, up and down from that height.
pub(super) fn beside_loop(
    diagram: &Diagram,
    shapes: &[Shape],
    row_of: &[Option<usize>],
    lanes: &[f64],
    labels: &[Label],
    index: usize,
    row: usize,
) -> (f64, f64) {
    let message = &diagram.messages[index];
    let (label_left, label_right) = label_span(diagram, lanes, message, &labels[index]);
    let crosses =
        |left: f64, right: f64| left < label_right + LOOP_GAP && label_left - LOOP_GAP < right;
    let (mut up, mut down): (f64, f64) = (0.0, 0.0);
    for (other, another) in diagram.messages.iter().enumerate() {
        if shapes[other] == Shape::Loop {
            continue;
        }
        let [source, target] = another.ends;
        let [from, to] = another.ends.map(|end| lanes[diagram.events[end].lifeline]);
        if shapes[other] == Shape::Level
            && row_of[source] == Some(row)
            && crosses(from.min(to), from.max(to))
        {
            (up, down) = (up.max(4.0), down.max(4.0));
        }
        let label = &labels[other];
        let end = if label.place == LabelPlace::BelowTarget {
            target
        } else {
            source
        };
        let (left, right) = label_span(diagram, lanes, another, label);
        let is_empty = label.name.is_empty() && label.item.is_empty();
        if is_empty || row_of[end] != Some(row) || !crosses(left, right) {
            continue;
        }
        let height = label.lift + label.height() + 5.0;
        if label.place.is_above() {
            up = up.max(height);
        } else {
            down = down.max(height);
        }
    }
    for one in loops(diagram, shapes, row_of) {
        let start = lanes[one.lane];
        let far = start + labels[one.message].room[0] + LOOP_WIDTH;
        if one.message == index || (one.top != row && one.bottom != row) || !crosses(start, far) {
            continue;
        }
        let (first, last) = slants(diagram, row_of, labels, one.message);
        if one.top == row {
            (up, down) = (up.max(4.0), down.max(first + 4.0));
        } else {
            (up, down) = (up.max(last + 4.0), down.max(4.0));
        }
    }
    let (first, last) = slants(diagram, row_of, labels, index);
    let rows = message.ends.map(|event| row_of[event]);
    if rows.iter().min() == Some(&Some(row)) {
        down = down.max(first);
    }
    if rows.iter().max() == Some(&Some(row)) {
        up = up.max(last);
    }
    (up, down)
}

/// The middle of the label of each loop: where nothing crosses it, near half the height of the
/// loop.
pub(super) fn place_loop_labels(
    diagram: &Diagram,
    shapes: &[Shape],
    row_of: &[Option<usize>],
    lanes: &[f64],
    rows: &[f64],
    labels: &mut [Label],
) {
    for one in loops(diagram, shapes, row_of) {
        let beside = |row| beside_loop(diagram, shapes, row_of, lanes, labels, one.message, row);
        let mut free = Vec::new();
        let mut from = rows[one.top] + beside(one.top).1;
        for (row, height) in rows
            .iter()
            .enumerate()
            .take(one.bottom + 1)
            .skip(one.top + 1)
        {
            let (up, down) = beside(row);
            if row == one.bottom || up > 0.0 || down > 0.0 {
                free.push((from, height - up));
                from = height + down;
            }
        }
        let height = labels[one.message].height();
        let half = (rows[one.top] + rows[one.bottom]) / 2.0;
        let wide = free
            .iter()
            .filter(|(start, end)| end - start >= height)
            .map(|(start, end)| half.max(start + height / 2.0).min(end - height / 2.0))
            .min_by(|one, other| (one - half).abs().total_cmp(&(other - half).abs()));
        let largest = || {
            free.iter()
                .rev()
                .max_by(|one, other| (one.1 - one.0).total_cmp(&(other.1 - other.0)))
                .map(|(start, end)| (start + end) / 2.0)
        };
        labels[one.message].middle = wide.or_else(largest).unwrap_or(half);
    }
}

type Point = (f64, f64);

/// Out to the right, down and back, and the arrowhead: its tip and its angle. At an event that
/// another message is at, the line is aslant. The gaps are those of the start and of the end from
/// their dots, and the length of the head.
pub(super) fn loop_line(
    from: Point,
    to: Point,
    label: &Label,
    [start, end, head]: [f64; 3],
) -> (String, (Point, f64)) {
    use super::{direction, n};
    let down = if to.1 < from.1 { -1.0 } else { 1.0 };
    let far = from.0 + label.room[0] + LOOP_WIDTH;
    let leave = (from.0 + START_SLANT.0, from.1 + down * START_SLANT.1);
    let back = (to.0 + END_SLANT.0, to.1 - down * END_SLANT.1);
    let at = |point: Point, unit: Point, by: f64| (point.0 + unit.0 * by, point.1 + unit.1 * by);
    let mut line = if label.slant[0] {
        let first = at(from, direction(from, leave).0, start);
        let (x, y) = (n(first.0), n(first.1));
        format!("M{x} {y}L{} {}", n(leave.0), n(leave.1))
    } else {
        format!("M{} {}", n(from.0 + start), n(from.1))
    };
    let back_at = if label.slant[1] { back.1 } else { to.1 };
    line.push_str(&format!("H{}V{}", n(far), n(back_at)));
    if label.slant[1] {
        let unit = direction(to, back).0;
        let stop = at(to, unit, end + head);
        line.push_str(&format!("H{}L{} {}", n(back.0), n(stop.0), n(stop.1)));
        (line, (at(to, unit, end), direction(back, to).1))
    } else {
        line.push_str(&format!("H{}", n(to.0 + end + head)));
        (line, ((to.0 + end, to.1), 180.0))
    }
}
