//! The Sequence View (SysML v2 8.2.3.9 and 9.2.20.2.7).
//!
//! From the notation: a part or port with a dashed lifeline under it, a message as a solid line
//! with an open, notched head labelled `name of Item` (Table 14), an event as a dot with its name
//! (`sq-proxy`), and a succession between events as a dashed line.
//!
//! The specification draws the messages one under another and says nothing of the ones that the
//! model leaves without an order. Here a lifeline is solid between two neighbours that the model
//! orders and dashed between two that it does not, a line beside it takes an order round the events
//! it leaves out, and a legend says how to read the two. A phase (`timeslice`) is a titled area
//! around its messages. A statement that contradicts the others is drawn in red.
//!
//! The order is the product's (`sysml_resolution`'s `diagram_query::sequence`); this only draws it.

mod crossings;
mod layout;
mod order;

use diagram_product::wire::{SequenceClosing, SequenceEndpoint, SequenceHead, SequenceScene};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use self::crossings::{crossings, SolidLine};
use self::layout::{
    event_name, label_span, port_name, Bar, Head, LabelPlace, Layout, Shape, EVENT_SIZE, ITEM_SIZE,
    KEYWORD_SIZE, LABEL_LINE, LOOP_WIDTH, MESSAGE_SIZE, NAME_SIZE, PHASE_ARROW_REACH,
    PHASE_ARROW_TRACK, PHASE_TITLE, PORT_HALF, PORT_SIZE, TYPE_SIZE,
};
use crate::behavior_common::PreparedView;
use crate::json_util::{as_array_opt, field};
use crate::svg::{format_number as n, regular_text_width, Element};
use crate::theme::Theme;

/// A sequence ready to draw. It travels in the prepared view's `meta.sequenceDiagram`. Indexes are
/// into the lists of this structure.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Diagram {
    lifelines: Vec<Lifeline>,
    events: Vec<Event>,
    messages: Vec<Message>,
    /// The two events of each succession.
    successions: Vec<[usize; 2]>,
    phases: Vec<Phase>,
    rows: Vec<Row>,
    contradictions: Vec<Contradiction>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lifeline {
    /// The prepared node it is.
    node: String,
    keyword: String,
    name: String,
    type_name: Option<String>,
    /// The lifeline of the part, on that of a port.
    owner: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Event {
    node: Option<String>,
    lifeline: usize,
    name: String,
    multiplicity: Option<String>,
    /// Declared by a `perform`, which is a kind of event (7.17.6).
    performed: bool,
    /// The events it comes right after.
    follows: Vec<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    node: String,
    name: String,
    /// The definition of what it carries.
    item: Option<String>,
    multiplicity: Option<String>,
    /// Its source event and its target event.
    ends: [usize; 2],
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Phase {
    node: String,
    name: String,
    /// The phase around it.
    owner: Option<usize>,
    /// The phases it comes right after.
    follows: Vec<usize>,
}

/// One height of the drawing.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    events: Vec<usize>,
    phase: Option<usize>,
}

/// Statements that cannot all hold.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contradiction {
    /// The succession that is left out of the order, when it is one that has a line.
    succession: Option<usize>,
    events: Vec<usize>,
}

/// The sequence of a scene, or `None` when the scene is of another kind. `nodes` are the prepared
/// ones and `raw_nodes` those of the product; `related` names the end of a relationship of the given
/// kind.
pub(crate) fn diagram(
    scene: &Value,
    nodes: &[Value],
    raw_nodes: &[Value],
    related: impl Fn(&str, usize) -> Option<String>,
) -> Option<Diagram> {
    let scene = SequenceScene::deserialize(scene).ok()?;
    let id = |node: usize| format!("n:{node}");
    let text = |value: &Value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let raw = |node: usize, key: &str| raw_nodes.get(node).and_then(|raw| text(field(raw, key)));
    let name = |node: usize| raw(node, "name").unwrap_or_default();
    // `event braking;` has no name of its own: it stands for `braking`.
    let event_name_of =
        |node: usize| raw(node, "name").or_else(|| related("referenceSubsetting", node));
    // A message whose end the model leaves open cannot be placed. The view says what is missing.
    let mut drawn = Vec::new();
    let messages = scene
        .messages
        .iter()
        .enumerate()
        .filter_map(|(index, message)| {
            let (
                SequenceEndpoint::Resolved { event: source },
                SequenceEndpoint::Resolved { event: target },
            ) = (&message.source, &message.target)
            else {
                return None;
            };
            drawn.push(index);
            Some(Message {
                node: id(message.node),
                name: message.label.clone().unwrap_or_default(),
                item: related("flowPayloadType", message.node),
                multiplicity: raw(message.node, "multiplicity"),
                ends: [*source, *target],
            })
        })
        .collect();
    Some(Diagram {
        lifelines: scene
            .lifelines
            .iter()
            .map(|lifeline| Lifeline {
                node: id(lifeline.node),
                keyword: head_keyword(lifeline.head).to_owned(),
                name: name(lifeline.node),
                type_name: nodes
                    .get(lifeline.node)
                    .and_then(|node| text(field(field(node, "attributes"), "typedByName"))),
                owner: lifeline.owner,
            })
            .collect(),
        events: scene
            .events
            .iter()
            .map(|event| Event {
                node: event.node.map(id),
                lifeline: event.lifeline,
                name: event.node.and_then(event_name_of).unwrap_or_default(),
                multiplicity: event.node.and_then(|node| raw(node, "multiplicity")),
                performed: event
                    .node
                    .and_then(|node| raw_nodes.get(node))
                    .is_some_and(|node| field(node, "metaclass") == "PerformActionUsage"),
                follows: event.follows.clone(),
            })
            .collect(),
        messages,
        successions: scene
            .successions
            .iter()
            .map(|succession| [succession.source, succession.target])
            .collect(),
        phases: scene
            .phases
            .iter()
            .map(|phase| Phase {
                node: id(phase.node),
                name: name(phase.node),
                owner: phase.owner,
                follows: phase.follows.clone(),
            })
            .collect(),
        rows: scene
            .rows
            .into_iter()
            .map(|row| Row {
                events: row.events,
                phase: row.phase,
            })
            .collect(),
        contradictions: scene
            .contradictions
            .into_iter()
            .map(|contradiction| Contradiction {
                succession: match contradiction.closing {
                    SequenceClosing::Succession { succession } => Some(succession),
                    SequenceClosing::Message { .. } | SequenceClosing::Phases => None,
                },
                events: contradiction.events,
            })
            .collect(),
    })
}

fn head_keyword(head: SequenceHead) -> &'static str {
    match head {
        SequenceHead::Part => "part",
        SequenceHead::Port => "port",
        SequenceHead::Subject => "subject",
        SequenceHead::Actor => "actor",
    }
}

/// The colours of the panel's sequence, on the canvas of the export.
struct Palette {
    head: &'static str,
    head_line: &'static str,
    keyword: &'static str,
    name: &'static str,
    type_name: &'static str,
    lifeline: &'static str,
    wire: &'static str,
    label: &'static str,
    item: &'static str,
    accent: &'static str,
    muted: &'static str,
    contradiction: &'static str,
    phase: &'static str,
    phase_title: &'static str,
    phase_line: &'static str,
}

const LIGHT: Palette = Palette {
    head: "#FFFFFF",
    head_line: "#3A3956",
    keyword: "#3D5596",
    name: "#040316",
    type_name: "#575670",
    lifeline: "#9C9BB0",
    wire: "#3A3956",
    label: "#1E1D33",
    item: "#2C4789",
    accent: "#3B5BAB",
    muted: "#6B6A82",
    contradiction: "#B91C1C",
    phase: "#FFFFFF",
    phase_title: "#E3E3EA",
    phase_line: "#C9C8D6",
};

const DARK: Palette = Palette {
    head: "#18172A",
    head_line: "#5E5C7A",
    keyword: "#8FA3D8",
    name: "#EBEBEB",
    type_name: "#A6A5BD",
    lifeline: "#5E5C7A",
    wire: "#A3A2BC",
    label: "#DCDCE6",
    item: "#C6D4F6",
    accent: "#9DB4EE",
    muted: "#8D8CA6",
    contradiction: "#F87171",
    phase: "#121122",
    phase_title: "#17162A",
    phase_line: "#2A2942",
};

struct Drawing<'a> {
    diagram: &'a Diagram,
    layout: Layout,
    palette: &'static Palette,
    canvas: &'static str,
}

/// The sequence in the view's frame, and the extent it covers.
pub(crate) fn render(prepared: &PreparedView, theme: &Theme) -> (Element, (f64, f64, f64, f64)) {
    let diagram = prepared
        .meta
        .get("sequenceDiagram")
        .and_then(|diagram| Diagram::deserialize(diagram).ok())
        .unwrap_or_default();
    let palette = if theme.color_scheme == "dark" {
        &DARK
    } else {
        &LIGHT
    };
    let mut root = Element::new("g").attr("class", "viz-root");
    let mut extent = (0.0, 0.0, 0.0, 14.0);
    if diagram.lifelines.is_empty() {
        root = root.child(text(
            "No part or port with a lifeline in the exposed elements",
            0.0,
            12.0,
            12.0,
            palette.muted,
        ));
    } else {
        let drawing = Drawing {
            layout: layout::layout(&diagram),
            diagram: &diagram,
            palette,
            canvas: theme.canvas_background,
        };
        extent = (0.0, 0.0, drawing.layout.width, drawing.layout.height);
        root = root.extend(drawing.layers());
        if let Some((legend, width, height)) = drawing.legend() {
            extent.2 = f64::max(extent.2, width);
            extent.3 += height;
            root = root.child(legend);
        }
    }
    // Distinct reasons can share a code (two unresolved relationship kinds): each is named once.
    let mut codes = Vec::new();
    for reason in as_array_opt(prepared.meta.get("projectionLimitations")) {
        if let Some(code) = field(reason, "code").as_str() {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
    }
    if !codes.is_empty() {
        extent.3 += 24.0;
        root = root.child(
            text(
                &format!("Incomplete projection: {}", codes.join(", ")),
                0.0,
                extent.3 - 4.0,
                11.0,
                palette.muted,
            )
            .attr("class", "sequence-projection-limitations"),
        );
    }
    crate::view_frame::enclose(root, &prepared.title, extent, theme)
}

impl Drawing<'_> {
    fn layers(&self) -> Vec<Element> {
        let layer =
            |class: &str, parts: Vec<Element>| Element::new("g").attr("class", class).extend(parts);
        let layout = &self.layout;
        let (order, phase_order) = self.order();
        vec![
            layer(
                "sequence-phase-areas",
                layout.bars.iter().map(|bar| self.phase_area(bar)).collect(),
            ),
            layer("sequence-lifelines", self.lifelines()),
            layer(
                "sequence-messages",
                (0..self.diagram.messages.len())
                    .filter_map(|message| self.message(message))
                    .collect(),
            ),
            layer("sequence-order", order),
            layer(
                "sequence-phases",
                layout.bars.iter().map(|bar| self.phase(bar)).collect(),
            ),
            // Over the halos of the solid lines and the titles, which would hide a dash or a head.
            layer("sequence-successions", self.successions()),
            layer("sequence-phase-order", phase_order),
            layer(
                "sequence-message-labels",
                (0..self.diagram.messages.len())
                    .filter_map(|message| self.label(message))
                    .collect(),
            ),
            layer(
                "sequence-events",
                (0..self.diagram.events.len())
                    .filter_map(|event| self.event(event))
                    .collect(),
            ),
        ]
    }

    fn lifelines(&self) -> Vec<Element> {
        let (layout, palette) = (&self.layout, self.palette);
        let line = |lifeline: usize, top: f64| {
            let x = layout.lanes[lifeline];
            path(&format!("M{} {}V{}", n(x), n(top), n(layout.height)))
                .style("stroke", palette.lifeline)
                .style("stroke-width", "1.1px")
                .style("stroke-dasharray", "5 4")
        };
        let mut groups = Vec::new();
        for head in &layout.heads {
            let group = |lifeline: usize| {
                Element::new("g").attr("class", "sequence-lifeline").attr(
                    "data-node-id",
                    self.diagram.lifelines[lifeline].node.clone(),
                )
            };
            groups.push(
                group(head.lifeline)
                    .child(line(head.lifeline, layout.head_height))
                    .extend(self.head(head)),
            );
            for port in &head.ports {
                let (x, bottom) = (layout.lanes[*port], layout.head_height);
                let (name, type_name) = port_name(self.diagram, *port);
                groups.push(
                    group(*port)
                        .child(line(*port, bottom + PORT_HALF))
                        .child(
                            rect(
                                x - PORT_HALF,
                                bottom - PORT_HALF,
                                2.0 * PORT_HALF,
                                2.0 * PORT_HALF,
                                palette.head,
                            )
                            .attr("rx", "3.5")
                            .style("stroke", palette.head_line)
                            .style("stroke-width", "1.25px"),
                        )
                        .child(self.halo(
                            two_spans(
                                (&name, palette.label),
                                (&type_name, palette.type_name, PORT_SIZE - 0.5),
                                x + 12.0,
                                bottom + 14.0,
                                PORT_SIZE,
                            ),
                            self.canvas,
                        )),
                );
            }
        }
        groups
    }

    fn head(&self, head: &Head) -> Vec<Element> {
        let (layout, palette) = (&self.layout, self.palette);
        let lifeline = &self.diagram.lifelines[head.lifeline];
        let left = layout.lanes[head.lifeline] - head.left;
        let last = head.ports.last().copied().unwrap_or(head.lifeline);
        let right = layout.lanes[last] + head.right;
        let middle = (left + right) / 2.0;
        let line = |content: &str, y: f64, size: f64, fill: &str| {
            text(content, middle, y, size, fill).attr("text-anchor", "middle")
        };
        let mut parts = vec![
            rect(left, 0.0, right - left, layout.head_height, palette.head)
                .attr("class", "node-background")
                .attr("rx", "10")
                .style("stroke", palette.head_line)
                .style("stroke-width", "1.25px"),
            line(
                &format!("«{}»", lifeline.keyword),
                15.0,
                KEYWORD_SIZE,
                palette.keyword,
            ),
            line(&lifeline.name, 31.0, NAME_SIZE, palette.name).style("font-weight", "600"),
        ];
        if let Some(type_name) = &lifeline.type_name {
            parts.push(line(
                &format!(": {type_name}"),
                47.0,
                TYPE_SIZE,
                palette.type_name,
            ));
        }
        parts
    }

    /// The sides of a phase, inside those of the phase around it.
    fn phase_sides(&self, bar: &Bar) -> (f64, f64) {
        let inset = 6.0 * bar.depth;
        (
            self.layout.margin - 6.0 + inset,
            self.layout.width - 8.0 - inset,
        )
    }

    fn phase_area(&self, bar: &Bar) -> Element {
        let (left, right) = self.phase_sides(bar);
        rect(
            left,
            bar.top,
            right - left,
            bar.bottom - bar.top,
            self.palette.phase,
        )
        .attr("rx", "6")
        .style("stroke", self.palette.phase_line)
    }

    fn phase(&self, bar: &Bar) -> Element {
        let palette = self.palette;
        let phase = &self.diagram.phases[bar.phase];
        let (left, right) = self.phase_sides(bar);
        Element::new("g")
            .attr("class", "sequence-phase")
            .attr("data-node-id", phase.node.clone())
            .child(
                rect(
                    left,
                    bar.top,
                    right - left,
                    PHASE_TITLE,
                    palette.phase_title,
                )
                .attr("rx", "6")
                .style("stroke", palette.phase_line),
            )
            .child(
                Element::new("text")
                    .attr_f("x", left + 10.0)
                    .attr_f("y", bar.top + 15.0)
                    .style("font-size", px(MESSAGE_SIZE))
                    .child(
                        Element::new("tspan")
                            .style("font-size", px(KEYWORD_SIZE))
                            .style("fill", palette.keyword)
                            .text("«timeslice»"),
                    )
                    .child(
                        Element::new("tspan")
                            .attr("dx", "5")
                            .style("font-weight", "600")
                            .style("fill", palette.name)
                            .text(phase.name.clone()),
                    ),
            )
    }

    /// The order on the lifelines: solid between two neighbours where the model sets it, and with a
    /// line beside the lifeline round the events that it leaves out. Elsewhere the dashes of the
    /// lifeline stay (`sq-lifeline`, 8.2.3.9).
    fn lifeline_order(&self) -> Vec<OrderStroke> {
        let (diagram, layout) = (self.diagram, &self.layout);
        let height_of = |event: usize| {
            layout
                .point(diagram, event)
                .map_or(0.0, |(_, height)| height)
        };
        let mut lines = Vec::new();
        for [earlier, later] in &layout.lines.straight {
            let x = layout.lanes[diagram.events[*earlier].lifeline];
            let ends = vec![(x, height_of(*earlier)), (x, height_of(*later))];
            let line = through(&ends);
            lines.push(OrderStroke {
                class: "sequence-order-set",
                ground: self.ground(*earlier),
                line: line.clone(),
                upright: line,
                shape: SolidLine {
                    strokes: vec![ends.clone()],
                    ends,
                },
                arrow: None,
            });
        }
        for bypass in &layout.lines.bypasses {
            let (Some(first), Some(last)) = (bypass.sources.first(), bypass.targets.last()) else {
                continue;
            };
            let lane = layout.lanes[bypass.lifeline];
            let x = lane + bypass.side * bypass.offset;
            let (top, bottom) = (height_of(*first), height_of(*last));
            // A bypass goes past one event at least, so what joins it has joined before anything
            // leaves.
            let turn = ((bottom - top) / 3.0).min(13.0);
            let joins = bypass.sources.iter().map(|event| {
                let y = height_of(*event);
                [(lane, y), (x, y + turn)]
            });
            let leaves = bypass.targets.iter().map(|event| {
                let y = height_of(*event);
                [(x, y - turn), (lane, y)]
            });
            let run = vec![(x, top + turn), (x, bottom - turn)];
            let upright = through(&run);
            let mut line = upright.clone();
            let mut strokes = vec![run];
            for (index, [from, to]) in joins.chain(leaves).enumerate() {
                let one = (from.0, from.1 + turn * 0.7);
                let other = (to.0, from.1 + turn * 0.3);
                line += &format!(
                    "M{} {}C{} {} {} {} {} {}",
                    n(from.0),
                    n(from.1),
                    n(one.0),
                    n(one.1),
                    n(other.0),
                    n(other.1),
                    n(to.0),
                    n(to.1)
                );
                // A little into the upright, which it runs on in.
                let mut points = points_on([from, one, other, to]);
                if index < bypass.sources.len() {
                    points.push((x, to.1 + turn / 2.0));
                } else {
                    points.insert(0, (x, from.1 - turn / 2.0));
                }
                strokes.push(points);
            }
            lines.push(OrderStroke {
                class: "sequence-order-bypass",
                ground: self.ground(*first),
                line,
                upright,
                shape: SolidLine {
                    strokes,
                    ends: bypass
                        .sources
                        .iter()
                        .chain(&bypass.targets)
                        .map(|event| (lane, height_of(*event)))
                        .collect(),
                },
                arrow: None,
            });
        }
        lines
    }

    /// The order as it is drawn, under the titles of the phases and over them.
    fn order(&self) -> (Vec<Element>, Vec<Element>) {
        let on_lifelines = self.lifeline_order();
        let between_phases = self.phase_order();
        let hide = |line: &str, ground: &'static str| {
            path(line)
                .style("stroke", ground)
                .style("stroke-width", "8px")
        };
        // The halo stops the messages that pass, so that the solid line reads as one. They pass only
        // the upright part: round a turn, the halo would cut the head of the message that arrives
        // there. Every halo is under every line: one bypass does not cut another.
        let mut under = on_lifelines
            .iter()
            .map(|line| hide(&line.upright, line.ground))
            .collect::<Vec<_>>();
        under.extend(
            on_lifelines
                .iter()
                .map(|line| self.solid(&line.line).attr("class", line.class)),
        );
        let mut over = between_phases
            .iter()
            .map(|line| {
                Element::new("g")
                    .attr("class", line.class)
                    .child(self.solid(&line.line))
            })
            .collect::<Vec<_>>();
        let lines = on_lifelines
            .iter()
            .chain(&between_phases)
            .collect::<Vec<_>>();
        let shapes = lines.iter().map(|line| &line.shape).collect::<Vec<_>>();
        for crossing in crossings(&shapes) {
            let part = through(&crossing.part);
            let pass = Element::new("g")
                .attr("class", "sequence-order-pass")
                .child(hide(&part, lines[crossing.over].ground))
                .child(self.solid(&part).style("stroke-linecap", "butt"));
            if crossing.over.max(crossing.under) < on_lifelines.len() {
                under.push(pass);
            } else {
                over.push(pass);
            }
        }
        // The gap where one line passes over another would cut a head that is near.
        over.extend(
            between_phases
                .iter()
                .filter_map(|line| line.arrow)
                .map(|tip| {
                    self.solid("M-6 -5L0 0L-6 5")
                        .attr("class", "sequence-phase-head")
                        .attr("transform", place(tip))
                }),
        );
        (under, over)
    }

    fn solid(&self, line: &str) -> Element {
        path(line)
            .style("stroke", self.palette.accent)
            .style("stroke-width", "2.6px")
            .style("stroke-linecap", "round")
            .style("stroke-linejoin", "round")
    }

    /// From phase to phase, when everything in one comes before everything in the other.
    fn phase_order(&self) -> Vec<OrderStroke> {
        let layout = &self.layout;
        layout
            .lines
            .phases
            .iter()
            .filter_map(|arrow| {
                let from = layout.bars.iter().rfind(|bar| bar.phase == arrow.earlier)?;
                let to = layout.bars.iter().find(|bar| bar.phase == arrow.later)?;
                let (from_left, _) = self.phase_sides(from);
                let (to_left, _) = self.phase_sides(to);
                let (points, angle) = match arrow.track {
                    None => {
                        let x = to_left + 16.0;
                        (vec![(x, from.bottom), (x, to.top - 2.0)], 90.0)
                    }
                    Some(track) => {
                        let tip = (to_left - 2.0, to.top + PHASE_TITLE / 2.0);
                        let x = layout.margin
                            - 14.0
                            - PHASE_ARROW_REACH
                            - PHASE_ARROW_TRACK * track as f64;
                        let start = from.bottom - 8.0;
                        (vec![(from_left, start), (x, start), (x, tip.1), tip], 0.0)
                    }
                };
                let (first, tip) = (*points.first()?, *points.last()?);
                let line = through(&points);
                Some(OrderStroke {
                    class: "sequence-phase-arrow",
                    ground: if self.diagram.phases[arrow.earlier].owner.is_some() {
                        self.palette.phase
                    } else {
                        self.canvas
                    },
                    line: line.clone(),
                    upright: line,
                    shape: SolidLine {
                        strokes: vec![points],
                        ends: vec![first, tip],
                    },
                    arrow: Some((tip, angle)),
                })
            })
            .collect()
    }

    /// How to read the order, inside the image: under the lifelines, with the width and the height
    /// it takes.
    fn legend(&self) -> Option<(Element, f64, f64)> {
        const LINE: f64 = 18.0;
        if self
            .diagram
            .rows
            .iter()
            .map(|row| row.events.len())
            .sum::<usize>()
            < 2
        {
            return None;
        }
        let palette = self.palette;
        let y = self.layout.height + 14.0;
        // An arrow with no message is dashed too, as a lifeline is: the legend shows which is which.
        let leads_across = |(index, [source, target]): (usize, &[usize; 2])| {
            let lane = |event: usize| self.layout.point(self.diagram, event).map(|(x, _)| x);
            let (from, to) = (lane(*source), lane(*target));
            from.is_some() && to.is_some() && from != to && self.contradiction_of(index).is_none()
        };
        let (arrow, start) = if self.layout.lines.across.is_empty()
            && !self
                .diagram
                .successions
                .iter()
                .enumerate()
                .any(leads_across)
        {
            (Vec::new(), 56.0)
        } else {
            (
                self.dashed_arrow((52.0, y), (86.0, y), palette.accent),
                88.0,
            )
        };
        let set = "The order is set when solid lines and arrows lead from one event to the other, \
                   on any lifeline.";
        let free = "When none do, either may come first, whatever their height.";
        let words =
            |content: &str, y: f64| text(content, start, y + 3.5, EVENT_SIZE, palette.type_name);
        let sample = |x: f64, y: f64, end: f64| path(&format!("M{} {}H{}", n(x), n(y), n(end)));
        let height = 14.0 + LINE + 8.0;
        let mut legend = Element::new("g")
            .attr("class", "sequence-legend")
            .extend(arrow)
            .child(self.solid(&format!("M2 {}H20", n(y))))
            .child(
                sample(27.0, y, 40.0)
                    .style("stroke", palette.wire)
                    .style("stroke-width", "1.4px"),
            )
            .child(self.message_head(((49.0, y), 0.0), palette.wire, self.canvas))
            .child(words(set, y))
            .child(
                sample(2.0, y + LINE, 46.0)
                    .style("stroke", palette.lifeline)
                    .style("stroke-width", "1.1px")
                    .style("stroke-dasharray", "5 4"),
            )
            .child(words(free, y + LINE));
        let width = start + regular_text_width(set, EVENT_SIZE);
        if self.layout.contradicted.is_empty() {
            return Some((legend, width, height));
        }
        let y = self.layout.height + height + 10.0;
        legend = legend
            .child(circle(start / 2.0 - 4.0, y, 4.0, palette.contradiction))
            .child(words(
                "Red: the model orders these events in a circle, so no run can follow all of it.",
                y,
            ));
        Some((legend, width, height + LINE))
    }

    /// The hollow, notched head of a message.
    fn message_head(
        &self,
        tip: ((f64, f64), f64),
        color: &'static str,
        ground: &'static str,
    ) -> Element {
        path("M0 0L-13 -5.5L-9 0L-13 5.5Z")
            .attr("transform", place(tip))
            .style("fill", ground)
            .style("stroke", color)
            .style("stroke-width", "1.2px")
            .style("stroke-linejoin", "round")
    }

    /// A dashed line with an open head from one event to another, clear of the dots of the others.
    fn dashed_arrow(&self, from: (f64, f64), to: (f64, f64), color: &'static str) -> Vec<Element> {
        let (line, tip) = self.clear_of_events(from, to, [6.0, 6.0, 0.0]);
        dashed(&line, tip, color)
    }

    /// Straight, or bent as little as it takes: over the dot of another event, the line would seem
    /// to stop there. It leaves room free at the two dots, and then for what its head draws.
    fn clear_of_events(
        &self,
        from: (f64, f64),
        to: (f64, f64),
        [at_start, at_end, head]: [f64; 3],
    ) -> (String, ((f64, f64), f64)) {
        const CLEARANCE: f64 = 9.0;
        let others = (0..self.diagram.events.len())
            .filter_map(|event| self.layout.point(self.diagram, event))
            .filter(|point| *point != from && *point != to)
            .collect::<Vec<_>>();
        let (unit, _) = direction(from, to);
        let start = (from.0 + unit.0 * at_start, from.1 + unit.1 * at_start);
        let bend = |bulge: f64| {
            let pull = (
                (from.0 + to.0) / 2.0 - unit.1 * bulge * 2.0,
                (from.1 + to.1) / 2.0 + unit.0 * bulge * 2.0,
            );
            let (end, angle) = direction(pull, to);
            let tip = (to.0 - end.0 * at_end, to.1 - end.1 * at_end);
            let stop = (tip.0 - end.0 * head, tip.1 - end.1 * head);
            let count = if bulge == 0.0 { 1 } else { 40 };
            let on = |step: i32| {
                let at = f64::from(step) / f64::from(count);
                let mix = |start: f64, pull: f64, tip: f64| {
                    (1.0 - at).powi(2) * start + 2.0 * at * (1.0 - at) * pull + at.powi(2) * tip
                };
                (mix(start.0, pull.0, tip.0), mix(start.1, pull.1, tip.1))
            };
            let clearance = others
                .iter()
                .flat_map(|point| (0..count).map(|step| distance(*point, on(step), on(step + 1))))
                .fold(f64::INFINITY, f64::min);
            let line = if bulge == 0.0 {
                format!("M{} {}L{} {}", n(start.0), n(start.1), n(stop.0), n(stop.1))
            } else {
                format!(
                    "M{} {}Q{} {} {} {}",
                    n(start.0),
                    n(start.1),
                    n(pull.0),
                    n(pull.1),
                    n(stop.0),
                    n(stop.1)
                )
            };
            (clearance, line, (tip, angle))
        };
        let mut best = bend(0.0);
        for bulge in [10.0, 18.0, 28.0, 40.0, 55.0]
            .into_iter()
            .flat_map(|bulge| [bulge, -bulge])
        {
            if best.0 >= CLEARANCE {
                break;
            }
            let next = bend(bulge);
            if next.0 > best.0 {
                best = next;
            }
        }
        (best.1, best.2)
    }

    fn contradiction_of(&self, succession: usize) -> Option<usize> {
        self.diagram
            .contradictions
            .iter()
            .position(|contradiction| contradiction.succession == Some(succession))
    }

    /// The successions that the lifelines do not already show: those between two lifelines, and one
    /// that contradicts the order of its own lifeline. Then the order between lifelines that no
    /// statement of the model says by itself.
    fn successions(&self) -> Vec<Element> {
        let (diagram, layout) = (self.diagram, &self.layout);
        let mut parts = Vec::new();
        for (index, [source, target]) in diagram.successions.iter().enumerate() {
            let (Some(from), Some(to)) = (
                layout.point(diagram, *source),
                layout.point(diagram, *target),
            ) else {
                continue;
            };
            let contradiction = self.contradiction_of(index);
            let color = if contradiction.is_some() {
                self.palette.contradiction
            } else {
                self.palette.accent
            };
            let drawn = if from.0 != to.0 {
                self.dashed_arrow(from, to, color)
            } else if let Some(contradiction) = contradiction {
                let bend = layout.bend(diagram, contradiction);
                let far = from.0 + bend / 0.75;
                let tip = (to.0 + bend.signum() * 5.0, to.1 + 6.0);
                let line = format!(
                    "M{} {}C{} {} {} {} {} {}",
                    n(from.0),
                    n(from.1),
                    n(far),
                    n(from.1),
                    n(far),
                    n(to.1 + 26.0),
                    n(tip.0),
                    n(tip.1)
                );
                dashed(&line, (tip, if bend < 0.0 { -38.0 } else { 218.0 }), color)
            } else {
                continue;
            };
            parts.push(
                Element::new("g")
                    .attr(
                        "class",
                        marked("sequence-succession", contradiction.is_some()),
                    )
                    .extend(drawn),
            );
        }
        for [earlier, later] in &layout.lines.across {
            if let (Some(from), Some(to)) = (
                layout.point(diagram, *earlier),
                layout.point(diagram, *later),
            ) {
                parts.push(
                    Element::new("g")
                        .attr("class", "sequence-order-across")
                        .extend(self.dashed_arrow(from, to, self.palette.accent)),
                );
            }
        }
        parts
    }

    fn message(&self, index: usize) -> Option<Element> {
        let (diagram, layout, palette) = (self.diagram, &self.layout, self.palette);
        let message = &diagram.messages[index];
        let [source, target] = message.ends;
        let from = layout.point(diagram, source)?;
        let to = layout.point(diagram, target)?;
        let contradicted = self.is_contradicted(message);
        let color = if contradicted {
            palette.contradiction
        } else {
            palette.wire
        };
        // The line stops short of the dots.
        let (start, end) = (5.0, 6.0);
        let (line, tip) = if layout.shapes[index] == Shape::Loop {
            let far = from.0 + layout.labels[index].room[0] + LOOP_WIDTH;
            let tip = (to.0 + end, to.1);
            (
                format!(
                    "M{} {}H{}V{}H{}",
                    n(from.0 + start),
                    n(from.1),
                    n(far),
                    n(to.1),
                    n(tip.0 + 9.0)
                ),
                (tip, 180.0),
            )
        } else {
            self.clear_of_events(from, to, [start, end, 9.0])
        };
        Some(
            Element::new("g")
                .attr("class", marked("sequence-message", contradicted))
                .attr("data-node-id", message.node.clone())
                .child(
                    path(&line)
                        .style("stroke", color)
                        .style("stroke-width", "1.4px"),
                )
                .child(self.message_head(tip, color, self.ground(source))),
        )
    }

    fn is_contradicted(&self, message: &Message) -> bool {
        let contradicted = &self.layout.contradicted;
        message
            .ends
            .iter()
            .all(|event| contradicted.contains(event))
    }

    /// `name of Item`, on one line or on two. It is over the lifelines, and its line under them.
    fn label(&self, index: usize) -> Option<Element> {
        let (layout, palette) = (&self.layout, self.palette);
        let message = &self.diagram.messages[index];
        let label = &layout.labels[index];
        let from = layout.point(self.diagram, message.ends[0])?;
        let to = layout.point(self.diagram, message.ends[1])?;
        let contradicted = self.is_contradicted(message);
        let (left, right) = label_span(self.diagram, &layout.lanes, message, label);
        let second_line = if label.two_lines { LABEL_LINE } else { 0.0 };
        // The baseline of the last line.
        let base = match label.place {
            LabelPlace::Middle | LabelPlace::AboveSource => from.1 - 6.0 - label.lift,
            LabelPlace::UnderMiddle | LabelPlace::BelowSource => {
                from.1 + 16.0 + second_line + label.lift
            }
            LabelPlace::BelowTarget => to.1 + 16.0 + second_line + label.lift,
            LabelPlace::BesideLoop => (from.1 + to.1) / 2.0 + 4.0 + second_line / 2.0,
        };
        // From the end of the line it stands at, so that it keeps to it in any font.
        let (x, anchor) = match label.place {
            LabelPlace::Middle | LabelPlace::UnderMiddle => ((left + right) / 2.0, "middle"),
            LabelPlace::AboveSource | LabelPlace::BelowSource if to.0 < from.0 => (right, "end"),
            LabelPlace::BelowTarget if to.0 > from.0 => (right, "end"),
            _ => (left, "start"),
        };
        let name_color = if contradicted {
            palette.contradiction
        } else {
            palette.label
        };
        let lines = if label.two_lines {
            vec![
                text(&label.name, x, base - LABEL_LINE, MESSAGE_SIZE, name_color)
                    .style("font-weight", "500"),
                text(&label.item, x, base, ITEM_SIZE, palette.item),
            ]
        } else if label.name.is_empty() && label.item.is_empty() {
            Vec::new()
        } else {
            vec![two_spans(
                (&label.name, name_color),
                (&label.item, palette.item, ITEM_SIZE),
                x,
                base,
                MESSAGE_SIZE,
            )]
        };
        let ground = self.ground(message.ends[0]);
        Some(
            Element::new("g")
                .attr("class", "sequence-message-label")
                .attr("data-node-id", message.node.clone())
                .extend(
                    lines
                        .into_iter()
                        .map(|line| self.halo(line.attr("text-anchor", anchor), ground)),
                ),
        )
    }

    /// The dot of an event, with its name where it tells something.
    fn event(&self, index: usize) -> Option<Element> {
        let palette = self.palette;
        let event = &self.diagram.events[index];
        let (x, y) = self.layout.point(self.diagram, index)?;
        let contradicted = self.layout.contradicted.contains(&index);
        let (dot, ink) = if contradicted {
            (palette.contradiction, palette.contradiction)
        } else {
            (palette.name, palette.type_name)
        };
        let label = self
            .layout
            .names
            .iter()
            .find(|name| name.event == index)
            .map(|name| {
                let mut label = Element::new("text")
                    .attr_f("x", x + name.side * (9.0 + name.away))
                    .attr_f("y", y + 3.6 + name.drop)
                    .attr("text-anchor", if name.side < 0.0 { "end" } else { "start" })
                    .style("font-size", px(EVENT_SIZE))
                    .style("fill", ink);
                if event.performed {
                    label = label.child(
                        Element::new("tspan")
                            .style("fill", palette.keyword)
                            .text("«perform» "),
                    );
                }
                let name = Element::new("tspan").text(event_name(self.diagram, index));
                self.halo(label.child(name), self.ground(index))
            });
        Some(
            Element::new("g")
                .attr("class", marked("sequence-event", contradicted))
                .maybe_attr("data-node-id", event.node.clone())
                .child(circle(x, y, 4.0, dot))
                .extend(label),
        )
    }

    /// What is under the row of an event.
    fn ground(&self, event: usize) -> &'static str {
        let phase = self.layout.row_of[event].and_then(|row| self.diagram.rows[row].phase);
        if phase.is_some() {
            self.palette.phase
        } else {
            self.canvas
        }
    }

    /// Text over a line, which it hides around itself.
    fn halo(&self, text: Element, ground: &'static str) -> Element {
        text.style("paint-order", "stroke")
            .style("stroke", ground)
            .style("stroke-width", "4px")
            .style("stroke-linejoin", "round")
    }
}

/// A line of the order.
struct OrderStroke {
    class: &'static str,
    ground: &'static str,
    line: String,
    /// The part that hides the messages under it.
    upright: String,
    shape: SolidLine,
    /// The head, on a line between two phases.
    arrow: Option<((f64, f64), f64)>,
}

fn through(points: &[(f64, f64)]) -> String {
    points
        .iter()
        .enumerate()
        .map(|(index, (x, y))| {
            let command = if index == 0 { 'M' } else { 'L' };
            format!("{command}{} {}", n(*x), n(*y))
        })
        .collect()
}

/// Points on a cubic curve.
fn points_on(controls: [(f64, f64); 4]) -> Vec<(f64, f64)> {
    (0..=16)
        .map(|step| {
            let at = f64::from(step) / 16.0;
            let rest = 1.0 - at;
            let weights = [
                rest.powi(3),
                3.0 * rest.powi(2) * at,
                3.0 * rest * at.powi(2),
                at.powi(3),
            ];
            controls
                .iter()
                .zip(weights)
                .fold((0.0, 0.0), |sum, (point, weight)| {
                    (sum.0 + point.0 * weight, sum.1 + point.1 * weight)
                })
        })
        .collect()
}

fn marked(class: &str, contradicted: bool) -> String {
    if contradicted {
        format!("{class} contradicted")
    } else {
        class.to_owned()
    }
}

/// A dashed line with an open head at its tip.
fn dashed(line: &str, tip: ((f64, f64), f64), color: &'static str) -> Vec<Element> {
    let stroke = |element: Element| {
        element
            .style("stroke", color)
            .style("stroke-width", "1.2px")
    };
    vec![
        stroke(path(line)).style("stroke-dasharray", "5 4"),
        stroke(path("M-8 -4.2L0 0L-8 4.2")).attr("transform", place(tip)),
    ]
}

/// From a point to the segment between two others.
fn distance(point: (f64, f64), from: (f64, f64), to: (f64, f64)) -> f64 {
    let (x, y) = (to.0 - from.0, to.1 - from.1);
    let length = (x * x + y * y).max(f64::MIN_POSITIVE);
    let along = (((point.0 - from.0) * x + (point.1 - from.1) * y) / length).clamp(0.0, 1.0);
    (from.0 + along * x - point.0).hypot(from.1 + along * y - point.1)
}

/// The unit vector from one point to another, and its angle in degrees.
fn direction(from: (f64, f64), to: (f64, f64)) -> ((f64, f64), f64) {
    let (x, y) = (to.0 - from.0, to.1 - from.1);
    let length = x.hypot(y).max(f64::MIN_POSITIVE);
    ((x / length, y / length), y.atan2(x).to_degrees())
}

fn place((point, angle): ((f64, f64), f64)) -> String {
    format!(
        "translate({} {}) rotate({})",
        n(point.0),
        n(point.1),
        n(angle)
    )
}

fn px(size: f64) -> String {
    format!("{}px", n(size))
}

fn path(d: &str) -> Element {
    Element::new("path").attr("d", d).style("fill", "none")
}

fn circle(x: f64, y: f64, radius: f64, fill: &str) -> Element {
    Element::new("circle")
        .attr_f("cx", x)
        .attr_f("cy", y)
        .attr_f("r", radius)
        .style("fill", fill)
}

fn rect(x: f64, y: f64, width: f64, height: f64, fill: &str) -> Element {
    Element::new("rect")
        .attr_f("x", x)
        .attr_f("y", y)
        .attr_f("width", width)
        .attr_f("height", height)
        .style("fill", fill)
}

fn text(content: &str, x: f64, y: f64, size: f64, fill: &str) -> Element {
    Element::new("text")
        .attr_f("x", x)
        .attr_f("y", y)
        .style("font-size", px(size))
        .style("fill", fill)
        .text(content)
}

/// Two texts on one line, the second one after a space when there is a first.
fn two_spans(first: (&str, &str), second: (&str, &str, f64), x: f64, y: f64, size: f64) -> Element {
    let mut line = Element::new("text")
        .attr_f("x", x)
        .attr_f("y", y)
        .style("font-size", px(size));
    if !first.0.is_empty() {
        line = line.child(
            Element::new("tspan")
                .style("font-weight", "500")
                .style("fill", first.1)
                .text(first.0),
        );
    }
    if !second.0.is_empty() {
        let mut span = Element::new("tspan");
        if !first.0.is_empty() {
            span = span.attr("dx", "5");
        }
        line = line.child(
            span.style("font-size", px(second.2))
                .style("fill", second.1)
                .text(second.0),
        );
    }
    line
}
