//! Whether the drawing of a sequence says the order of the model, and nothing else. The order is
//! read back from the drawing alone: from a dot, down the solid lines and along the arrows. The
//! panel's drawing has the same tests (`view-renderer/test/sequence-order.test.ts`).

use diagram_draw::behavior_common::PreparedView;
use diagram_draw::render_sequence_view_svg;
use diagram_draw::theme::LIGHT;
use diagram_draw::xml::{self, XmlNode};
use serde_json::{json, Value};

type Point = (f64, f64);

/// Which event leads to which.
type Leads = Vec<Vec<bool>>;

fn closure(mut leads: Leads) -> Leads {
    let count = leads.len();
    for between in 0..count {
        for earlier in 0..count {
            for later in 0..count {
                leads[earlier][later] |= leads[earlier][between] && leads[between][later];
            }
        }
    }
    leads
}

/// What comes right after what, with nothing between the two.
fn right_after(precedes: &Leads) -> Vec<Vec<usize>> {
    let all = 0..precedes.len();
    all.clone()
        .map(|later| {
            all.clone()
                .filter(|earlier| {
                    precedes[*earlier][later]
                        && !all
                            .clone()
                            .any(|between| precedes[*earlier][between] && precedes[between][later])
                })
                .collect()
        })
        .collect()
}

struct Model {
    diagram: Value,
    precedes: Leads,
}

/// A sequence nobody would write: events and messages on a few lifelines, successions at random,
/// and phases with or without an order between them.
fn tangled(roll: &mut impl FnMut(usize) -> usize) -> Model {
    let lanes = 1 + roll(5);
    let phases = [0, 2 + roll(3)][roll(2)];
    let height = 3 + roll(14);
    let mut lane_of = Vec::new();
    let mut phase_of = Vec::new();
    let mut row_of = Vec::new();
    let mut rows: Vec<(Vec<usize>, Option<usize>)> = Vec::new();
    let mut messages = Vec::new();
    for row in 0..height {
        let phase = (phases > 0).then(|| row * phases / height);
        let source = lane_of.len();
        lane_of.push(roll(lanes));
        phase_of.push(phase);
        row_of.push(rows.len());
        rows.push((vec![source], phase));
        if roll(3) == 0 {
            continue;
        }
        let target = source + 1;
        lane_of.push(roll(lanes));
        phase_of.push(phase);
        messages.push([source, target]);
        if lane_of[source] != lane_of[target] && roll(4) > 0 {
            rows.last_mut().unwrap().0.push(target);
        } else {
            rows.push((vec![target], phase));
        }
        row_of.push(rows.len() - 1);
    }
    let events = lane_of.len();
    // A product has no succession for a statement with a phase at one end: only its order.
    let (mut successions, mut other_statements) = (Vec::new(), Vec::new());
    for _ in 0..roll(2 * height) {
        let (one, other) = (roll(events), roll(events));
        if row_of[one] != row_of[other] {
            let statements = if roll(4) == 0 {
                &mut other_statements
            } else {
                &mut successions
            };
            statements.push(if row_of[one] < row_of[other] {
                [one, other]
            } else {
                [other, one]
            });
        }
    }
    let mut phase_precedes = vec![vec![false; phases]; phases];
    for (earlier, laters) in phase_precedes.iter_mut().enumerate() {
        for later in &mut laters[earlier + 1..] {
            *later = roll(5) < 2;
        }
    }
    let phase_precedes = closure(phase_precedes);
    let by_phase = |earlier: usize, later: usize| {
        matches!((phase_of[earlier], phase_of[later]),
            (Some(earlier), Some(later)) if phase_precedes[earlier][later])
    };
    let mut precedes = vec![vec![false; events]; events];
    for (earlier, laters) in precedes.iter_mut().enumerate() {
        for (later, leads) in laters.iter_mut().enumerate() {
            let ends = [earlier, later];
            *leads = [&messages, &successions, &other_statements]
                .iter()
                .any(|statements| statements.contains(&ends))
                || by_phase(earlier, later);
        }
    }
    let precedes = closure(precedes);
    let follows = right_after(&precedes);
    let phase_follows = right_after(&phase_precedes);
    let diagram = json!({
        "lifelines": (0..lanes).map(|lane| json!({"node": format!("n:{lane}"), "keyword": "part",
            "name": format!("lane{lane}"), "typeName": null, "owner": null})).collect::<Vec<_>>(),
        "events": (0..events).map(|event| json!({"node": null, "lifeline": lane_of[event],
            "name": format!("event{event}{}", "x".repeat(event * 7 % 40)), "multiplicity": null, "performed": false,
            "follows": follows[event].iter().filter(|earlier| !by_phase(**earlier, event))
                .collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "messages": messages.iter().map(|ends| json!({"node": "n:0", "name": "message",
            "item": null, "multiplicity": null, "ends": ends})).collect::<Vec<_>>(),
        "successions": successions,
        "phases": (0..phases).map(|phase| json!({"node": "n:0", "name": format!("phase{phase}"),
            "owner": null, "follows": phase_follows[phase]})).collect::<Vec<_>>(),
        "rows": rows.iter().map(|(events, phase)| json!({"events": events, "phase": phase}))
            .collect::<Vec<_>>(),
        "contradictions": [],
    });
    Model { diagram, precedes }
}

fn layer<'a>(node: &'a XmlNode, class: &str) -> Option<&'a XmlNode> {
    if node.attrs.get("class").is_some_and(|found| found == class) {
        return Some(node);
    }
    node.children.iter().find_map(|child| layer(child, class))
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(|part: char| !(part.is_ascii_digit() || part == '.' || part == '-'))
        .filter_map(|number| number.parse().ok())
        .collect()
}

/// The pieces of a path. A curve gives its two ends and the points it bends toward.
fn pieces(path: &XmlNode) -> Vec<Vec<Point>> {
    let mut pieces: Vec<Vec<Point>> = Vec::new();
    let mut rest = path.attrs["d"].as_str();
    while let Some(command) = rest.chars().next() {
        let end = rest[1..]
            .find(|next: char| next.is_ascii_alphabetic())
            .map_or(rest.len(), |end| end + 1);
        let values = numbers(&rest[1..end]);
        rest = &rest[end..];
        if command == 'M' {
            pieces.push(vec![(values[0], values[1])]);
            continue;
        }
        let piece = pieces.last_mut().unwrap();
        let (x, y) = *piece.last().unwrap();
        match command {
            'H' => piece.push((values[0], y)),
            'V' => piece.push((x, values[0])),
            _ => piece.extend(values.chunks(2).map(|point| (point[0], point[1]))),
        }
    }
    pieces
}

/// A stroke of a path as short segments, with its curves as they are drawn.
fn traced(piece: &[Point]) -> Vec<Point> {
    if piece.len() == 2 {
        return piece.to_vec();
    }
    let on = |at: f64| {
        let mut points = piece.to_vec();
        while points.len() > 1 {
            points = points
                .windows(2)
                .map(|pair| {
                    let mix = |from: f64, to: f64| from + (to - from) * at;
                    (mix(pair[0].0, pair[1].0), mix(pair[0].1, pair[1].1))
                })
                .collect();
        }
        points[0]
    };
    (0..=40).map(|step| on(f64::from(step) / 40.0)).collect()
}

/// Where two strokes cross.
fn crossings(one: &[Point], other: &[Point]) -> Vec<Point> {
    let side = |from: Point, to: Point, point: Point| {
        (to.0 - from.0) * (point.1 - from.1) - (to.1 - from.1) * (point.0 - from.0)
    };
    let mut found = Vec::new();
    for first in one.windows(2) {
        for second in other.windows(2) {
            let (a, b, c, d) = (first[0], first[1], second[0], second[1]);
            let (start, end) = (side(c, d, a), side(c, d, b));
            if start * end < -1e-6 && side(a, b, c) * side(a, b, d) < -1e-6 {
                let along = start / (start - end);
                found.push((a.0 + (b.0 - a.0) * along, a.1 + (b.1 - a.1) * along));
            }
        }
    }
    found
}

fn distance(one: Point, other: Point) -> f64 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// The order that the drawing says, by the index of the events, and how many solid lines cross.
fn read(svg: &str) -> (Leads, usize) {
    let tree = xml::parse(svg);
    let part = |class: &str| layer(&tree, class).unwrap_or_else(|| panic!("no {class}"));
    let dots = part("sequence-events")
        .children
        .iter()
        .map(|event| {
            let dot = event
                .children
                .iter()
                .find(|child| child.tag == "circle")
                .unwrap();
            (
                dot.attrs["cx"].parse().unwrap(),
                dot.attrs["cy"].parse().unwrap(),
            )
        })
        .collect::<Vec<Point>>();
    // A line that ends nowhere, or between two dots, misleads.
    let dot_at = |point: Point, within: f64| {
        let found = (0..dots.len())
            .filter(|dot| distance(dots[*dot], point) <= within)
            .collect::<Vec<_>>();
        assert_eq!(found.len(), 1, "dots at {point:?}");
        found[0]
    };
    let mut leads = vec![vec![false; dots.len()]; dots.len()];

    let mut runs = Vec::new();
    let mut joins = Vec::new();
    let mut leaves = Vec::new();
    for line in &part("sequence-order").children {
        match line.attrs.get("class").map(String::as_str) {
            Some("sequence-order-set") => {
                let piece = &pieces(line)[0];
                let (from, to) = (dot_at(piece[0], 0.2), dot_at(piece[1], 0.2));
                let passes = dots.iter().any(|(x, y)| {
                    (x - piece[0].0).abs() < 1.0 && *y > piece[0].1 + 1.0 && *y < piece[1].1 - 1.0
                });
                assert!(!passes, "a solid line passes over an event");
                leads[from][to] = true;
            }
            Some("sequence-order-bypass") => {
                for piece in pieces(line) {
                    let (first, last) = (piece[0], *piece.last().unwrap());
                    if piece.len() == 2 {
                        runs.push((first.0, first.1, last.1));
                    } else if dots.iter().any(|dot| distance(*dot, first) < 0.2) {
                        joins.push((dot_at(first, 0.2), last));
                    } else {
                        leaves.push((first, dot_at(last, 0.2)));
                    }
                }
            }
            _ => {}
        }
    }
    for (index, (x, top, bottom)) in runs.iter().enumerate() {
        assert!(
            !dots
                .iter()
                .any(|dot| (dot.0 - x).abs() < 5.0 && dot.1 > *top && dot.1 < *bottom),
            "a bypass passes over an event"
        );
        for (other, from, to) in &runs[..index] {
            assert!(
                from >= bottom || top >= to || (other - x).abs() > 8.0,
                "two bypasses on one place"
            );
        }
    }
    for (from, joined) in &joins {
        for (left, to) in &leaves {
            let is_run = runs.iter().any(|(x, top, bottom)| {
                (x - joined.0).abs() < 0.2
                    && (x - left.0).abs() < 0.2
                    && *top <= joined.1 + 0.2
                    && joined.1 <= left.1 + 0.2
                    && left.1 <= bottom + 0.2
            });
            leads[*from][*to] |= is_run;
        }
    }

    // Two solid lines that cross do not meet: one of them goes over the other.
    let mut passes = Vec::new();
    let mut lines = Vec::new();
    for line in part("sequence-order")
        .children
        .iter()
        .chain(&part("sequence-phase-order").children)
    {
        match line.attrs.get("class").map(String::as_str) {
            Some("sequence-order-pass") => passes.extend(pieces(&line.children[0]).concat()),
            Some("sequence-phase-head") => {}
            Some("sequence-phase-arrow") => lines.push(vec![pieces(&line.children[0])[0].clone()]),
            Some(_) => lines.push(pieces(line).iter().map(|piece| traced(piece)).collect()),
            None => {}
        }
    }
    let mut crossed = 0;
    for (index, one) in lines.iter().enumerate() {
        for other in &lines[..index] {
            for (one, other) in one
                .iter()
                .flat_map(|one| other.iter().map(move |other| (one, other)))
            {
                for at in crossings(one, other) {
                    if dots.iter().any(|dot| distance(*dot, at) < 3.0) {
                        continue;
                    }
                    crossed += 1;
                    assert!(
                        passes.iter().any(|pass| distance(*pass, at) < 2.0),
                        "two lines seem to meet at {at:?}"
                    );
                }
            }
        }
    }
    // The names stand clear of the lines beside the lifelines. A letter is wider than this.
    for event in &part("sequence-events").children {
        for name in event.children.iter().filter(|child| child.tag == "text") {
            let [x, y] = ["x", "y"].map(|key| name.attrs[key].parse::<f64>().unwrap());
            let words = name.children.iter().map(|span| span.text.as_str());
            let words = words.collect::<String>();
            assert!(!words.is_empty(), "an event has a name");
            let width = 5.2 * words.len() as f64;
            let (left, right) = if name.attrs["text-anchor"] == "end" {
                (x - width, x)
            } else {
                (x, x + width)
            };
            for (at, top, bottom) in &runs {
                let cuts = *at > left && *at < right && y - 4.0 > *top && y - 4.0 < *bottom;
                assert!(!cuts, "the name {words} cuts a line");
            }
        }
    }

    for arrow in part("sequence-messages")
        .children
        .iter()
        .chain(&part("sequence-successions").children)
    {
        let line = &pieces(&arrow.children[0])[0];
        let place = numbers(&arrow.children[1].attrs["transform"]);
        let (from, to) = (dot_at(line[0], 7.0), dot_at((place[0], place[1]), 7.0));
        leads[from][to] = true;
        // A message to its own lifeline has corners, and the others a line or a curve.
        if line.len() <= 3 {
            let line = traced(line);
            let passes = (0..dots.len())
                .filter(|dot| *dot != from && *dot != to)
                .any(|dot| {
                    line.windows(2).any(|part| {
                        let steps = distance(part[0], part[1]).ceil() as usize;
                        (0..=steps).any(|step| {
                            let at = step as f64 / steps.max(1) as f64;
                            let mix = |from: f64, to: f64| from + (to - from) * at;
                            distance(
                                dots[dot],
                                (mix(part[0].0, part[1].0), mix(part[0].1, part[1].1)),
                            ) < 5.0
                        })
                    })
                });
            assert!(!passes, "an arrow passes over an event");
        }
    }

    // From all that is inside one phase to all that is inside the other.
    let boxes = part("sequence-phase-areas")
        .children
        .iter()
        .map(|area| ["x", "y", "width", "height"].map(|name| area.attrs[name].parse().unwrap()))
        .collect::<Vec<[f64; 4]>>();
    let inside = |[left, top, width, height]: [f64; 4]| {
        (0..dots.len())
            .filter(|dot| {
                let (x, y) = dots[*dot];
                x > left && x < left + width && y > top && y < top + height
            })
            .collect::<Vec<_>>()
    };
    for arrow in &part("sequence-phase-order").children {
        if arrow.attrs["class"] != "sequence-phase-arrow" {
            continue;
        }
        let piece = &pieces(&arrow.children[0])[0];
        let (first, last) = (piece[0], *piece.last().unwrap());
        let is_straight = piece.len() == 2;
        let from = boxes.iter().find(|[left, top, _, height]| {
            if is_straight {
                (first.1 - top - height).abs() < 0.2
            } else {
                (first.0 - left).abs() < 0.2 && first.1 > *top && first.1 < top + height
            }
        });
        let to = boxes.iter().find(|[left, top, _, height]| {
            if is_straight {
                (last.1 + 2.0 - top).abs() < 0.2
            } else {
                (last.0 + 2.0 - left).abs() < 0.2 && last.1 > *top && last.1 < top + height
            }
        });
        for earlier in inside(*from.expect("a phase where the arrow starts")) {
            for later in inside(*to.expect("a phase where the arrow ends")) {
                leads[earlier][later] = true;
            }
        }
    }
    (closure(leads), crossed)
}

#[test]
fn the_drawing_says_the_order_of_the_model_and_nothing_else() {
    let (mut ordered, mut free, mut crossed) = (0, 0, 0);
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut roll = |sides: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % sides as u64) as usize
    };
    for index in 0..200 {
        let Model { diagram, precedes } = tangled(&mut roll);
        let prepared: PreparedView = serde_json::from_value(json!({
            "title": "tangled", "view": "sequence-view", "nodes": [], "edges": [],
            "meta": {"sequenceDiagram": diagram},
        }))
        .unwrap();
        let svg = render_sequence_view_svg(&prepared, &LIGHT, 0.0, 0.0);
        let (read, crossings) = read(&svg);
        crossed += crossings;
        assert_eq!(read.len(), precedes.len(), "every event is a dot");
        for earlier in 0..precedes.len() {
            for later in 0..precedes.len() {
                assert_eq!(
                    read[earlier][later], precedes[earlier][later],
                    "model {index}: event{earlier} before event{later}"
                );
                if precedes[earlier][later] {
                    ordered += 1;
                } else if earlier != later && !precedes[later][earlier] {
                    free += 1;
                }
            }
        }
        if precedes.len() > 1 {
            assert!(svg.contains("The order is set when solid lines and arrows lead"));
        }
    }
    // Enough of both, so that neither "always" nor "never" passes.
    assert!(
        ordered > 5000 && free > 5000 && crossed > 100,
        "{ordered} {free} {crossed}"
    );
}

#[test]
fn a_long_name_stays_clear_of_the_lines_beside_the_next_lifeline() {
    let event = |lifeline: usize, name: &str, follows: &[usize]| {
        json!({"node": null, "lifeline": lifeline, "name": name, "multiplicity": null,
            "performed": false, "follows": follows})
    };
    let lifeline = |name: &str| json!({"node": "n:0", "keyword": "part", "name": name, "typeName": null, "owner": null});
    let message = |ends: [usize; 2]| json!({"node": "n:0", "name": "go", "item": null, "multiplicity": null, "ends": ends});
    let row = |events: &[usize]| json!({"events": events, "phase": null});
    let prepared: PreparedView = serde_json::from_value(json!({
        "title": "names", "view": "sequence-view", "nodes": [], "edges": [],
        "meta": {"sequenceDiagram": {
            "lifelines": [lifeline("pump"), lifeline("tank"), lifeline("valve")],
            "events": [
                event(1, "opened", &[]),
                event(0, &"x".repeat(18), &[]),
                event(1, "levelRead", &[4]),
                event(1, "closed", &[0]),
                event(0, "", &[]),
                event(2, "", &[2]),
                event(2, "", &[0]),
                event(1, "asked", &[]),
                event(1, "settled", &[7]),
                event(2, "", &[7]),
            ],
            // The one from the pump keeps the lines further from the tank, and those to the valve
            // keep them on the side of the pump.
            "messages": [message([4, 2]), message([2, 5]), message([0, 6]), message([7, 9])],
            "successions": [], "phases": [], "contradictions": [],
            "rows": [row(&[7, 9]), row(&[0, 6]), row(&[1]), row(&[4, 2, 5]), row(&[3]), row(&[8])],
        }},
    }))
    .unwrap();
    // Reading it checks that no name cuts a line.
    let (leads, _) = read(&render_sequence_view_svg(&prepared, &LIGHT, 0.0, 0.0));
    assert!(leads[7][8] && leads[0][3] && !leads[0][1] && !leads[0][2]);
}

#[test]
fn a_message_to_oneself_goes_round_the_ones_during_it() {
    let event = |follows: &[usize]| {
        json!({"node": null, "lifeline": 0, "name": "", "multiplicity": null,
            "performed": false, "follows": follows})
    };
    let message = |name: &str, ends: [usize; 2]| json!({"node": "n:0", "name": name, "item": null, "multiplicity": null, "ends": ends});
    let rows = [0, 1, 2, 3].map(|event| json!({"events": [event], "phase": null}));
    let prepared: PreparedView = serde_json::from_value(json!({
        "title": "loops", "view": "sequence-view", "nodes": [], "edges": [],
        "meta": {"sequenceDiagram": {
            "lifelines": [{"node": "n:0", "keyword": "part", "name": "pump", "typeName": null, "owner": null}],
            "events": [event(&[]), event(&[0]), event(&[1]), event(&[2])],
            "messages": [message("wholeCheck", [0, 3]), message("quickCheck", [1, 2])],
            "successions": [], "phases": [], "contradictions": [],
            "rows": rows,
        }},
    }))
    .unwrap();
    let svg = render_sequence_view_svg(&prepared, &LIGHT, 0.0, 0.0);
    // Where the text that holds `name` starts.
    let text = |name: &str| {
        let before = &svg[..svg.find(name).expect("the name")];
        let element = &before[before.rfind("<text").expect("its text")..];
        let x = element.split_once(" x=\"").expect("a place").1;
        x[..x.find('"').unwrap()].parse::<f64>().unwrap()
    };
    // Each name stands beside its own line, so the outer line is past the inner name.
    assert!(text("wholeCheck") - text("quickCheck") > 60.0);
}

/// Messages that share their events: a message to oneself starts or ends where another one does.
fn shared(roll: &mut impl FnMut(usize) -> usize) -> Value {
    let lanes = 2 + roll(2);
    let (mut lane_of, mut rows, mut messages) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..4 + roll(5) {
        let first = lane_of.len();
        let mut loops = Vec::new();
        for lane in 0..lanes {
            // Mostly from the event right before, and now and then from one further up.
            let before = (0..first)
                .filter(|event| lane_of[*event] == lane)
                .collect::<Vec<usize>>();
            if before.is_empty() || roll(2) == 0 {
                continue;
            }
            let last = before.len() - 1;
            let source = before[if roll(3) == 0 {
                roll(before.len())
            } else {
                last
            }];
            loops.push([source, lane_of.len()]);
            lane_of.push(lane);
        }
        let lane = roll(lanes - 1);
        let mut ends = [lane, lane + 1].map(|lane| {
            let found = (first..lane_of.len()).find(|event| lane_of[*event] == lane);
            found.unwrap_or_else(|| {
                lane_of.push(lane);
                lane_of.len() - 1
            })
        });
        if roll(2) == 0 {
            ends.reverse();
        }
        messages.push(ends);
        messages.extend(loops);
        rows.push((first..lane_of.len()).collect::<Vec<_>>());
    }
    json!({
        "lifelines": (0..lanes).map(|lane| json!({"node": format!("n:{lane}"), "keyword": "part",
            "name": format!("lane{lane}"), "typeName": null, "owner": null})).collect::<Vec<_>>(),
        "events": lane_of.iter().enumerate().map(|(event, lane)| json!({"node": null,
            "lifeline": lane, "name": format!("event{event}"), "multiplicity": null,
            "performed": false, "follows": messages.iter().filter(|ends| ends[1] == event)
                .map(|ends| ends[0]).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "messages": messages.iter().map(|ends| json!({"node": "n:0",
            "name": format!("message{}", "x".repeat(roll(30))), "item": null,
            "multiplicity": null, "ends": ends})).collect::<Vec<_>>(),
        "successions": [], "phases": [], "contradictions": [],
        "rows": rows.iter().map(|events| json!({"events": events, "phase": null}))
            .collect::<Vec<_>>(),
    })
}

/// The points of a line, a pixel from one another.
fn dotted(line: &[Point]) -> Vec<Point> {
    line.windows(2)
        .flat_map(|part| {
            let (from, to) = (part[0], part[1]);
            let steps = distance(from, to).round().max(1.0);
            (0..steps as usize).map(move |step| {
                let at = step as f64 / steps;
                (from.0 + (to.0 - from.0) * at, from.1 + (to.1 - from.1) * at)
            })
        })
        .collect()
}

/// A message as it is drawn.
struct Arrow {
    line: Vec<Point>,
    /// The two sides of its head, from the tip.
    head: Vec<Point>,
    start: Point,
    tip: Point,
    is_loop: bool,
}

#[test]
fn a_message_to_oneself_stays_off_the_others_at_its_events() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut roll = |sides: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % sides as u64) as usize
    };
    let mut meets = 0;
    for model in 0..150 {
        let prepared: PreparedView = serde_json::from_value(json!({
            "title": "shared", "view": "sequence-view", "nodes": [], "edges": [],
            "meta": {"sequenceDiagram": shared(&mut roll)},
        }))
        .unwrap();
        let svg = render_sequence_view_svg(&prepared, &LIGHT, 0.0, 0.0);
        read(&svg);
        let tree = xml::parse(&svg);
        let arrows = layer(&tree, "sequence-messages")
            .unwrap()
            .children
            .iter()
            .map(|arrow| {
                let line = &pieces(&arrow.children[0])[0];
                let [x, y, angle] = numbers(&arrow.children[1].attrs["transform"])[..] else {
                    panic!("a head without a place");
                };
                let (sin, cos) = angle.to_radians().sin_cos();
                let head = [-5.5, 5.5]
                    .iter()
                    .flat_map(|half| (1..=13).map(move |step| (f64::from(step) / 13.0, half)))
                    .map(|(at, half)| {
                        let (back, across) = (-13.0 * at, half * at);
                        (x + back * cos - across * sin, y + back * sin + across * cos)
                    })
                    .collect();
                Arrow {
                    line: dotted(line),
                    head,
                    start: line[0],
                    tip: (x, y),
                    is_loop: line.len() > 2,
                }
            })
            .collect::<Vec<_>>();
        // Two lines that start or end at one event do so within the size of a dot.
        let same = |one: Point, other: Point| distance(one, other) < 14.0;
        let near = |points: &[Point], line: &[Point], within: f64| {
            points
                .iter()
                .filter(|point| line.iter().any(|place| distance(**point, *place) < within))
                .count()
        };
        for (index, one) in arrows.iter().enumerate().filter(|(_, one)| one.is_loop) {
            for (at, other) in arrows.iter().enumerate().filter(|(at, _)| *at != index) {
                let (starts, ends) = (same(one.start, other.start), same(one.tip, other.tip));
                if other.is_loop && (starts || ends) {
                    continue;
                }
                if starts || ends || same(one.start, other.tip) || same(one.tip, other.start) {
                    meets += 1;
                }
                let along = near(&one.line, &other.line, 2.0);
                assert!(
                    along <= 8,
                    "model {model}: message {index} lies on message {at} for {along} px"
                );
                assert!(
                    near(&one.head, &other.line, 1.2) == 0
                        && near(&other.head, &one.line, 1.2) == 0,
                    "model {model}: a head of message {index} or {at} is on the other line"
                );
            }
        }
        // No line of a loop cuts a label. A letter is wider than this.
        let mut texts = Vec::new();
        for label in &layer(&tree, "sequence-message-labels").unwrap().children {
            for text in label.children.iter().filter(|child| child.tag == "text") {
                let [x, y] = ["x", "y"].map(|key| text.attrs[key].parse::<f64>().unwrap());
                let words = text.children.iter().map(|span| span.text.len());
                let width = 5.2 * (words.sum::<usize>() + text.text.len()) as f64;
                assert!(width > 0.0, "a message has a name");
                let left = match text.attrs["text-anchor"].as_str() {
                    "middle" => x - width / 2.0,
                    "end" => x - width,
                    _ => x,
                };
                texts.push((left, left + width, y - 4.0));
            }
        }
        for one in arrows.iter().filter(|one| one.is_loop) {
            for (left, right, middle) in &texts {
                let cuts = one
                    .line
                    .iter()
                    .any(|(x, y)| x > left && x < right && (y - middle).abs() < 3.0);
                assert!(!cuts, "model {model}: a loop cuts a label");
            }
        }
        for (index, one) in texts.iter().enumerate() {
            for other in &texts[..index] {
                let covers = one.0 < other.1 && other.0 < one.1 && (one.2 - other.2).abs() < 9.0;
                assert!(!covers, "model {model}: two labels cover each other");
            }
        }
    }
    assert!(meets > 200, "{meets}");
}
