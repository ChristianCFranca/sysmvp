//! Where two solid lines cross without meeting, one goes over the other: a reader follows the solid
//! lines from event to event, and must not turn into a line that only passes.

type Point = (f64, f64);

pub(super) struct SolidLine {
    /// The strokes of the line, each as points close to one another.
    pub strokes: Vec<Vec<Point>>,
    /// Where it starts and ends. Lines that touch here do meet.
    pub ends: Vec<Point>,
}

pub(super) struct Crossing {
    pub over: usize,
    pub under: usize,
    /// The part of the line that goes over, on both sides of the crossing.
    pub part: Vec<Point>,
}

/// How far the line that goes over is drawn again, on each side.
const REACH: f64 = 6.0;
/// Closer than this to an end of both lines, they meet.
const MEETS: f64 = 3.0;

pub(super) fn crossings(lines: &[&SolidLine]) -> Vec<Crossing> {
    let strokes = lines
        .iter()
        .enumerate()
        .flat_map(|(line, SolidLine { strokes, .. })| {
            strokes
                .iter()
                .map(move |points| (line, points.as_slice(), extent(points)))
        })
        .collect::<Vec<_>>();
    let meets =
        |line: usize, at: Point| lines[line].ends.iter().any(|end| between(*end, at) < MEETS);
    let mut found: Vec<(Point, Crossing)> = Vec::new();
    for (index, one) in strokes.iter().enumerate() {
        for other in &strokes[index + 1..] {
            if one.0 == other.0 || !overlap(one.2, other.2) {
                continue;
            }
            for (i, first) in one.1.windows(2).enumerate() {
                for (j, second) in other.1.windows(2).enumerate() {
                    let Some(at) = meeting([first[0], first[1]], [second[0], second[1]]) else {
                        continue;
                    };
                    if meets(one.0, at) && meets(other.0, at) {
                        continue;
                    }
                    if !goes_past(one.1, i, at, second) || !goes_past(other.1, j, at, first) {
                        continue;
                    }
                    // The one that turns goes over the one that runs down.
                    let (over, step, under) = if slope(first) <= slope(second) {
                        (one, i, other)
                    } else {
                        (other, j, one)
                    };
                    let is_known = found.iter().any(|(known, crossing)| {
                        crossing.over == over.0
                            && crossing.under == under.0
                            && between(*known, at) < 1.0
                    });
                    if !is_known {
                        found.push((
                            at,
                            Crossing {
                                over: over.0,
                                under: under.0,
                                part: around(over.1, step, at, REACH),
                            },
                        ));
                    }
                }
            }
        }
    }
    found.into_iter().map(|(_, crossing)| crossing).collect()
}

fn between(one: Point, other: Point) -> f64 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

fn slope(segment: &[Point]) -> f64 {
    (segment[1].1 - segment[0].1).abs() / ((segment[1].0 - segment[0].0).abs() + 1e-9)
}

/// The left, right, top and bottom of a stroke.
fn extent(points: &[Point]) -> [f64; 4] {
    points.iter().fold(
        [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ],
        |[left, right, top, bottom], (x, y)| {
            [left.min(*x), right.max(*x), top.min(*y), bottom.max(*y)]
        },
    )
}

fn overlap(one: [f64; 4], other: [f64; 4]) -> bool {
    one[0] <= other[1] && other[0] <= one[1] && one[2] <= other[3] && other[2] <= one[3]
}

/// Where two segments cross. A point on the other line counts for one of its two sides.
fn meeting([a, b]: [Point; 2], [c, d]: [Point; 2]) -> Option<Point> {
    let (first, second) = (side_of(&[c, d], a), side_of(&[c, d], b));
    let is_over = |point: Point| side_of(&[a, b], point) >= 0.0;
    if (first >= 0.0) == (second >= 0.0) || is_over(c) == is_over(d) {
        return None;
    }
    let along = first / (first - second);
    Some((a.0 + along * (b.0 - a.0), a.1 + along * (b.1 - a.1)))
}

/// How far a point is from the line through a segment, on one side of it or on the other.
fn side_of(segment: &[Point], point: Point) -> f64 {
    let (from, to) = (segment[0], segment[1]);
    ((to.0 - from.0) * (point.1 - from.1) - (to.1 - from.1) * (point.0 - from.0))
        / between(from, to).max(f64::MIN_POSITIVE)
}

/// Whether a stroke goes on to the other side of a segment, and does not turn or stop there.
fn goes_past(points: &[Point], step: usize, at: Point, segment: &[Point]) -> bool {
    let near = around(points, step, at, 2.0);
    let [before, after] = [near[0], near[near.len() - 1]].map(|point| side_of(segment, point));
    before.abs().min(after.abs()) > 0.1 && (before > 0.0) != (after > 0.0)
}

/// The points of a stroke at most this far from a place on its segment number `step`.
fn around(points: &[Point], step: usize, at: Point, reach: f64) -> Vec<Point> {
    let walk = |ahead: &mut dyn Iterator<Item = &Point>| {
        let mut passed = Vec::new();
        let (mut last, mut left) = (at, reach);
        for next in ahead {
            let length = between(last, *next);
            if length >= left {
                let share = left / length;
                passed.push((
                    last.0 + (next.0 - last.0) * share,
                    last.1 + (next.1 - last.1) * share,
                ));
                break;
            }
            passed.push(*next);
            (last, left) = (*next, left - length);
        }
        passed
    };
    let mut part = walk(&mut points[..=step].iter().rev());
    part.reverse();
    part.push(at);
    part.extend(walk(&mut points[step + 1..].iter()));
    part
}
