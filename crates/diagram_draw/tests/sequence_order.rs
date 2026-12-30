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
            "name": format!("event{event}"), "multiplicity": null, "performed": false,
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

fn distance(one: Point, other: Point) -> f64 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// The order that the drawing says, by the index of the events.
fn read(svg: &str) -> Leads {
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

    for arrow in part("sequence-messages")
        .children
        .iter()
        .chain(&part("sequence-successions").children)
    {
        let start = pieces(&arrow.children[0])[0][0];
        let place = numbers(&arrow.children[1].attrs["transform"]);
        leads[dot_at(start, 7.0)][dot_at((place[0], place[1]), 7.0)] = true;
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
    closure(leads)
}

#[test]
fn the_drawing_says_the_order_of_the_model_and_nothing_else() {
    let (mut ordered, mut free) = (0, 0);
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
        let read = read(&svg);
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
    assert!(ordered > 5000 && free > 5000, "{ordered} {free}");
}
