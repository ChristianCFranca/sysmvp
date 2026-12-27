//! The Sequence View (SysML v2 8.2.3.9 and 9.2.20.2.7).
//!
//! From the notation: a part or port with a dashed lifeline under it, a message as a solid line
//! with an open, notched head labelled `name of Item` (Table 14), an event as a dot with its name
//! (`sq-proxy`), and a succession between events as a dashed line.
//!
//! The specification draws the messages one under another and says nothing of the ones that the
//! model leaves without an order. Beside the notation, on the left, a rail says it: solid between
//! two rows that the model orders, dotted between two that it does not, with a brace around each
//! stretch where the order is open. A phase (`timeslice`) is a titled area around its messages. A
//! statement that contradicts the others is drawn in red.
//!
//! The order is the product's (`sysml_resolution`'s `diagram_query::sequence`); this only draws it.

mod layout;

use diagram_product::wire::{
    SequenceClosing, SequenceEndpoint, SequenceHead, SequenceScene, SequenceStretch,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use self::layout::{
    event_name, label_span, port_name, Bar, EventName, Head, Label, LabelPlace, Layout, Shape,
    EVENT_SIZE, ITEM_SIZE, KEYWORD_SIZE, LABEL_LINE, LOOP_WIDTH, MESSAGE_SIZE, NAME_SIZE,
    PHASE_TITLE, PORT_HALF, PORT_SIZE, TYPE_SIZE,
};
use crate::behavior_common::PreparedView;
use crate::json_util::{as_array_opt, field};
use crate::svg::{format_number as n, Element};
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
    stretches: Vec<Stretch>,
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
}

/// One height of the drawing.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    events: Vec<usize>,
    phase: Option<usize>,
    /// The rows above it that the model does not put before it.
    unordered_with: Vec<usize>,
}

/// Rows whose order the model leaves open.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stretch {
    first: usize,
    last: usize,
    /// Whether no two of its rows are ordered.
    unordered: bool,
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
            })
            .collect(),
        rows: scene
            .rows
            .into_iter()
            .map(|row| Row {
                events: row.events,
                phase: row.phase,
                unordered_with: row.unordered_with,
            })
            .collect(),
        stretches: scene
            .stretches
            .iter()
            .map(
                |SequenceStretch {
                     first,
                     last,
                     unordered,
                 }| Stretch {
                    first: *first,
                    last: *last,
                    unordered: *unordered,
                },
            )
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
        vec![
            layer(
                "sequence-phase-areas",
                layout.bars.iter().map(|bar| self.phase_area(bar)).collect(),
            ),
            layer("sequence-lifelines", self.lifelines()),
            layer(
                "sequence-phases",
                layout.bars.iter().map(|bar| self.phase(bar)).collect(),
            ),
            layer("sequence-order", self.order()),
            layer("sequence-successions", self.successions()),
            layer(
                "sequence-messages",
                (0..self.diagram.messages.len())
                    .filter_map(|message| self.message(message))
                    .collect(),
            ),
            layer(
                "sequence-events",
                layout
                    .names
                    .iter()
                    .filter_map(|name| self.event(name))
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
            self.layout.rail - 6.0 + inset,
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

    /// The rail on the left: what the model orders, and what it leaves open.
    fn order(&self) -> Vec<Element> {
        let (layout, palette) = (&self.layout, self.palette);
        let x = layout.rail - 22.0;
        let mut parts = Vec::new();
        for (index, row) in self.diagram.rows.iter().enumerate().skip(1) {
            let line = path(&format!(
                "M{} {}V{}",
                n(x),
                n(layout.rows[index - 1]),
                n(layout.rows[index])
            ))
            .style("stroke", palette.accent)
            .style("stroke-width", "1.6px");
            parts.push(if row.unordered_with.last() != Some(&(index - 1)) {
                line.attr("class", "sequence-order-set")
            } else {
                line.attr("class", "sequence-order-open")
                    .style("stroke-dasharray", "1.5 4")
                    .style("stroke-linecap", "round")
            });
        }
        parts.extend(
            layout
                .rows
                .iter()
                .map(|y| circle(x, *y, 2.6, palette.accent)),
        );
        for stretch in &self.diagram.stretches {
            let (top, bottom) = (layout.rows[stretch.first], layout.rows[stretch.last]);
            let words = if stretch.unordered {
                ["any", "order"]
            } else {
                ["order", "partly set"]
            };
            parts.push(
                path(&format!(
                    "M{} {}h-5V{}h5",
                    n(x - 8.0),
                    n(top - 5.0),
                    n(bottom + 5.0)
                ))
                .attr("class", "sequence-order-brace")
                .style("stroke", palette.muted),
            );
            let middle = (top + bottom) / 2.0;
            for (word, y) in words.into_iter().zip([middle - 2.0, middle + 11.0]) {
                parts.push(
                    text(word, x - 19.0, y, EVENT_SIZE, palette.muted).attr("text-anchor", "end"),
                );
            }
        }
        parts
    }

    /// The successions that vertical order does not already show: those between two lifelines, and
    /// one that contradicts the order of its own lifeline.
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
            let contradiction = diagram
                .contradictions
                .iter()
                .position(|contradiction| contradiction.succession == Some(index));
            let color = if contradiction.is_some() {
                self.palette.contradiction
            } else {
                self.palette.accent
            };
            let (line, tip) = if from.0 != to.0 {
                let (unit, angle) = direction(from, to);
                let start = (from.0 + unit.0 * 6.0, from.1 + unit.1 * 6.0);
                let tip = (to.0 - unit.0 * 6.0, to.1 - unit.1 * 6.0);
                (
                    format!("M{} {}L{} {}", n(start.0), n(start.1), n(tip.0), n(tip.1)),
                    (tip, angle),
                )
            } else if let Some(contradiction) = contradiction {
                let bend = layout.bend(diagram, contradiction);
                let far = from.0 + bend / 0.75;
                let tip = (to.0 + bend.signum() * 5.0, to.1 + 6.0);
                (
                    format!(
                        "M{} {}C{} {} {} {} {} {}",
                        n(from.0),
                        n(from.1),
                        n(far),
                        n(from.1),
                        n(far),
                        n(to.1 + 26.0),
                        n(tip.0),
                        n(tip.1)
                    ),
                    (tip, if bend < 0.0 { -38.0 } else { 218.0 }),
                )
            } else {
                continue;
            };
            let stroke = |element: Element| {
                element
                    .style("stroke", color)
                    .style("stroke-width", "1.2px")
            };
            parts.push(
                Element::new("g")
                    .attr(
                        "class",
                        marked("sequence-succession", contradiction.is_some()),
                    )
                    .child(stroke(path(&line)).style("stroke-dasharray", "5 4"))
                    .child(stroke(path("M-8 -4.2L0 0L-8 4.2")).attr("transform", place(tip))),
            );
        }
        parts
    }

    fn message(&self, index: usize) -> Option<Element> {
        let (diagram, layout, palette) = (self.diagram, &self.layout, self.palette);
        let message = &diagram.messages[index];
        let [source, target] = message.ends;
        let from = layout.point(diagram, source)?;
        let to = layout.point(diagram, target)?;
        let contradicted =
            layout.contradicted.contains(&source) && layout.contradicted.contains(&target);
        let color = if contradicted {
            palette.contradiction
        } else {
            palette.wire
        };
        // The line stops short of a dot.
        let gap = |event: usize, room: f64| if layout.is_named(event) { room } else { 0.0 };
        let (line, tip) = if layout.shapes[index] == Shape::Loop {
            let far = from.0 + LOOP_WIDTH;
            let tip = (to.0 + gap(target, 6.0), to.1);
            (
                format!(
                    "M{} {}H{}V{}H{}",
                    n(from.0 + gap(source, 5.0)),
                    n(from.1),
                    n(far),
                    n(to.1),
                    n(tip.0 + 9.0)
                ),
                (tip, 180.0),
            )
        } else {
            let (unit, angle) = direction(from, to);
            let start = gap(source, 5.0);
            let end = gap(target, 6.0);
            let tip = (to.0 - unit.0 * end, to.1 - unit.1 * end);
            (
                format!(
                    "M{} {}L{} {}",
                    n(from.0 + unit.0 * start),
                    n(from.1 + unit.1 * start),
                    n(tip.0 - unit.0 * 9.0),
                    n(tip.1 - unit.1 * 9.0)
                ),
                (tip, angle),
            )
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
                .child(
                    path("M0 0L-13 -5.5L-9 0L-13 5.5Z")
                        .attr("transform", place(tip))
                        .style("fill", self.ground(source))
                        .style("stroke", color)
                        .style("stroke-width", "1.2px")
                        .style("stroke-linejoin", "round"),
                )
                .extend(self.label(message, &layout.labels[index], from, to, contradicted)),
        )
    }

    /// `name of Item`, on one line or on two.
    fn label(
        &self,
        message: &Message,
        label: &Label,
        from: (f64, f64),
        to: (f64, f64),
        contradicted: bool,
    ) -> Vec<Element> {
        let palette = self.palette;
        let (left, right) = label_span(self.diagram, &self.layout.lanes, message, label);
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
        lines
            .into_iter()
            .map(|line| self.halo(line.attr("text-anchor", anchor), ground))
            .collect()
    }

    fn event(&self, name: &EventName) -> Option<Element> {
        let palette = self.palette;
        let event = &self.diagram.events[name.event];
        let (x, y) = self.layout.point(self.diagram, name.event)?;
        let contradicted = self.layout.contradicted.contains(&name.event);
        let (dot, ink) = if contradicted {
            (palette.contradiction, palette.contradiction)
        } else {
            (palette.name, palette.type_name)
        };
        let mut label = Element::new("text")
            .attr_f("x", x + name.side * 9.0)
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
        let label = label.child(Element::new("tspan").text(event_name(self.diagram, name.event)));
        Some(
            Element::new("g")
                .attr("class", marked("sequence-event", contradicted))
                .maybe_attr("data-node-id", event.node.clone())
                .child(circle(x, y, 4.0, dot))
                .child(self.halo(label, self.ground(name.event))),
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

fn marked(class: &str, contradicted: bool) -> String {
    if contradicted {
        format!("{class} contradicted")
    } else {
        class.to_owned()
    }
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
