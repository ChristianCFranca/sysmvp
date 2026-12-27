//! The relationship matrix of a Grid View (SysML v2 9.2.20.2.5): the exposed elements on two axes
//! and their relationships where the axes meet.
//!
//! The specification gives the matrix no graphical notation of its own. This is the table the
//! editor's panel shows, drawn once: a cell is filled for each of its relationships and names it
//! (`sat`, `not sat`, `ver`), an arrow points at the end the relationship points at, and a satisfy
//! says whether the model's values back it (`✓`, `✗`, `?`). An element of either `expose` that
//! nothing relates is marked, since the matrix is read for what is missing as well.
//!
//! The panel's own drawing is `vscode/view-renderer/src/grid`; the colours are its tokens.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::json_util::{as_array, as_string, field};
use crate::svg::{estimated_text_width, format_number as n, Element};
use crate::sysml_node::notation_keyword;
use crate::theme::Theme;
use crate::view_frame::view_frame;

/// A matrix ready to draw. It travels in the prepared view's `meta.matrix`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Matrix {
    rows: Vec<Entry>,
    columns: Vec<Entry>,
    marks: Vec<Mark>,
    /// The axes list every element of their `expose`, related or not: an empty row is a gap.
    complete: bool,
}

/// An element on an axis.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    /// The prepared node it is.
    node: String,
    /// The short name (`SYS-01`): a requirement's ID.
    id: Option<String>,
    /// The name, with the chain it was reached through (`kettle.heater`).
    name: String,
    /// The keyword it is declared with, which groups the axis (`requirement`).
    keyword: String,
}

/// One relationship in one cell.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mark {
    row: usize,
    column: usize,
    edge: String,
    /// The edge's kind, or the prefix keyword of a dependency or connection (`refinement`).
    kind: String,
    /// The relationship the mark belongs to. A connection between three elements has a mark for
    /// every pair of its ends, and is one relationship.
    relationship: usize,
    points: Points,
    claim: Option<Claim>,
}

/// The edges of the product whose relationship is declared by an element of its own, which a keyword
/// of the model can prefix (`#refinement dependency`, `#conflict connection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PrefixedEdge {
    Dependency,
    Connection,
}

/// The end of its relationship a mark points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Points {
    Row,
    Column,
    /// A connection has neither a source nor a target.
    Neither,
}

/// What the model's values say of a satisfy: whether what it claims is so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Claim {
    Holds,
    DoesNotHold,
    NotDecided,
}

impl Claim {
    fn sign(self) -> &'static str {
        match self {
            Claim::Holds => "✓",
            Claim::DoesNotHold => "✗",
            Claim::NotDecided => "?",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Claim::Holds => "holds",
            Claim::DoesNotHold => "does not hold",
            Claim::NotDecided => "not decided",
        }
    }
}

/// How a kind of relationship is written and coloured, and whether it is a trace. Typing and
/// specialization relate elements too, and stay out of a matrix that has traces to show.
struct Kind {
    key: &'static str,
    label: &'static str,
    short: &'static str,
    color: fn(&Palette) -> &'static str,
    trace: bool,
}

const fn kind(
    key: &'static str,
    label: &'static str,
    short: &'static str,
    color: fn(&Palette) -> &'static str,
    trace: bool,
) -> Kind {
    Kind {
        key,
        label,
        short,
        color,
        trace,
    }
}

/// The kinds a matrix can hold, in the order its legend lists them.
const KINDS: &[Kind] = &[
    kind("satisfy", "satisfy", "sat", |p| p.satisfy, true),
    kind("not-satisfy", "not satisfy", "not sat", |p| p.satisfy, true),
    kind("verify", "verify", "ver", |p| p.verify, true),
    kind("derivation", "#derivation", "der", |p| p.derivation, true),
    kind("refinement", "#refinement", "ref", |p| p.refinement, true),
    kind("frame", "frame", "frame", |p| p.frame, true),
    kind("allocate", "allocate", "alloc", |p| p.allocate, true),
    kind("dependency", "dependency", "dep", |p| p.dependency, true),
    kind("connection", "connection", "conn", |p| p.dependency, true),
    kind("typing", "defined by", "typ", |p| p.structural, false),
    kind(
        "specializes",
        "specializes",
        "spec",
        |p| p.structural,
        false,
    ),
    kind("subsetting", "subsets", "sub", |p| p.structural, false),
    kind(
        "redefinition",
        "redefines",
        "redef",
        |p| p.structural,
        false,
    ),
    kind(
        "reference-subsetting",
        "references",
        "refs",
        |p| p.structural,
        false,
    ),
    kind("bind", "bind", "bind", |p| p.structural, false),
];

fn known_kind(key: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.key == key)
}

/// The kind as SysML writes it. An unknown one is a keyword of the model (`#conflict connection`).
fn kind_label(key: &str) -> String {
    known_kind(key).map_or_else(|| format!("#{key}"), |kind| kind.label.to_owned())
}

fn kind_short(key: &str) -> String {
    known_kind(key).map_or_else(
        || key.chars().take(4).collect(),
        |kind| kind.short.to_owned(),
    )
}

fn is_trace(key: &str) -> bool {
    known_kind(key).is_none_or(|kind| kind.trace)
}

fn kind_color(key: &str, palette: &Palette) -> &'static str {
    known_kind(key).map_or(palette.dependency, |kind| (kind.color)(palette))
}

/// The matrix's colours: `themes.*.grid` of the panel's tokens.
struct Palette {
    fill: &'static str,
    header_fill: &'static str,
    header_text: &'static str,
    id_text: &'static str,
    muted: &'static str,
    rule: &'static str,
    strong_rule: &'static str,
    gap_fill: &'static str,
    gap_text: &'static str,
    satisfy: &'static str,
    unmet_fill: &'static str,
    unmet_text: &'static str,
    verify: &'static str,
    derivation: &'static str,
    refinement: &'static str,
    frame: &'static str,
    allocate: &'static str,
    dependency: &'static str,
    structural: &'static str,
}

const LIGHT: Palette = Palette {
    fill: "#FFFFFF",
    header_fill: "#E6E6EE",
    header_text: "#040316",
    id_text: "#112655",
    muted: "#7A7990",
    rule: "#DCDCE4",
    strong_rule: "#B5B4C6",
    gap_fill: "#FEF3C7",
    gap_text: "#92400E",
    satisfy: "#0F766E",
    unmet_fill: "#B91C1C",
    unmet_text: "#FFFFFF",
    verify: "#7C3AED",
    derivation: "#2563EB",
    refinement: "#C2410C",
    frame: "#BE185D",
    allocate: "#A16207",
    dependency: "#475569",
    structural: "#8A93A2",
};

const DARK: Palette = Palette {
    fill: "#121122",
    header_fill: "#1B1A30",
    header_text: "#EBEBEB",
    id_text: "#B5C6F2",
    muted: "#8584A0",
    rule: "#232238",
    strong_rule: "#3A3955",
    gap_fill: "#3A2A06",
    gap_text: "#FCD34D",
    satisfy: "#2DD4BF",
    unmet_fill: "#F87171",
    unmet_text: "#121122",
    verify: "#C4B5FD",
    derivation: "#93C5FD",
    refinement: "#FDBA74",
    frame: "#F9A8D4",
    allocate: "#FDE047",
    dependency: "#A9B4C4",
    structural: "#6F7A8C",
};

/// The matrix of a grid projection, or `None` when the projection is a table.
pub(crate) fn matrix(projection: &Value) -> Option<Matrix> {
    let metadata = field(projection, "metadata");
    if field(metadata, "layout").as_str() != Some("relationship-matrix") {
        return None;
    }
    let nodes = as_array(field(projection, "nodes"));
    let edges = as_array(field(projection, "edges"));
    let index = |value: &Value| value.as_u64().map(|index| index as usize);
    let axis = |key: &str| {
        as_array(field(metadata, key))
            .iter()
            .filter_map(index)
            .filter(|node| *node < nodes.len())
            .collect::<Vec<_>>()
    };
    let (rows, columns) = (axis("rows"), axis("columns"));
    let mut connections = HashMap::new();
    let marks = as_array(field(metadata, "cells"))
        .iter()
        .filter_map(|cell| {
            let row = index(field(cell, "row"))?;
            let column = index(field(cell, "column"))?;
            let edge_index = index(field(cell, "edge"))?;
            let edge = edges.get(edge_index)?;
            let origin = index(field(edge, "origin"));
            let edge_kind = field(edge, "kind").as_str()?;
            let prefixed = PrefixedEdge::deserialize(field(edge, "kind")).ok();
            let connection = prefixed == Some(PrefixedEdge::Connection);
            Some(Mark {
                row: rows.iter().position(|node| *node == row)?,
                column: columns.iter().position(|node| *node == column)?,
                edge: format!("e:{edge_index}"),
                kind: prefixed
                    .and_then(|_| prefix_keyword(nodes, origin))
                    .unwrap_or(edge_kind)
                    .to_owned(),
                relationship: if connection {
                    *connections.entry(origin).or_insert(edge_index)
                } else {
                    edge_index
                },
                points: if connection {
                    Points::Neither
                } else if index(field(edge, "source")) == Some(row) {
                    Points::Column
                } else {
                    Points::Row
                },
                claim: origin
                    .and_then(|origin| nodes.get(origin))
                    .and_then(|node| claim(field(node, "satisfaction"))),
            })
        })
        .collect();
    let entries = |axis: Vec<usize>| axis.into_iter().map(|node| entry(nodes, node)).collect();
    Some(Matrix {
        rows: entries(rows),
        columns: entries(columns),
        marks,
        complete: field(metadata, "complete").as_bool() == Some(true),
    })
}

/// The first keyword a declaration is prefixed with (`#refinement dependency`).
fn prefix_keyword(nodes: &[Value], owner: Option<usize>) -> Option<&str> {
    let owner = owner? as u64;
    nodes
        .iter()
        .filter(|node| field(node, "owner").as_u64() == Some(owner))
        .find_map(|node| field(node, "prefixKeyword").as_str())
}

/// A requirement written only in words has nothing to evaluate, and its mark no sign.
fn claim(satisfaction: &Value) -> Option<Claim> {
    let verdict = field(satisfaction, "verdict").as_str()?;
    if matches!(verdict, "not-run" | "no-constraint") {
        return None;
    }
    Some(match field(satisfaction, "claimHolds").as_bool() {
        Some(true) => Claim::Holds,
        Some(false) => Claim::DoesNotHold,
        None => Claim::NotDecided,
    })
}

/// The keyword a metaclass is declared with (`PerformActionUsage` is a `perform`).
fn keyword(metaclass: &str) -> String {
    const SHORTENED: &[(&str, &str)] = &[
        ("AcceptActionUsage", "accept"),
        ("AssertConstraintUsage", "assert constraint"),
        ("AssignmentActionUsage", "assign"),
        ("BindingConnectorAsUsage", "binding"),
        ("EnumerationDefinition", "enum def"),
        ("EnumerationUsage", "enum"),
        ("ExhibitStateUsage", "exhibit"),
        ("IncludeUseCaseUsage", "include"),
        ("PerformActionUsage", "perform"),
        ("SatisfyRequirementUsage", "satisfy"),
        ("SendActionUsage", "send"),
        ("SuccessionAsUsage", "succession"),
    ];
    if let Some(keyword) = notation_keyword(metaclass) {
        return keyword.to_owned();
    }
    if let Some((_, keyword)) = SHORTENED.iter().find(|(name, _)| *name == metaclass) {
        return (*keyword).to_owned();
    }
    let mut words = String::new();
    for character in metaclass.chars() {
        if character.is_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.extend(character.to_lowercase());
    }
    match words.strip_suffix(" definition") {
        Some(kind) => format!("{kind} def"),
        None => words.strip_suffix(" usage").unwrap_or(&words).to_owned(),
    }
}

fn entry(nodes: &[Value], index: usize) -> Entry {
    let keyword = |node: &Value| keyword(&as_string(field(node, "metaclass"), "Element"));
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    let mut current = Some(index);
    while let Some((at, node)) = current.and_then(|at| Some((at, nodes.get(at)?))) {
        if !seen.insert(at) {
            break;
        }
        names.push(
            field(node, "name")
                .as_str()
                .map_or_else(|| format!("({})", keyword(node)), str::to_owned),
        );
        current = field(node, "owner").as_u64().map(|owner| owner as usize);
    }
    names.reverse();
    let node = &nodes[index];
    Entry {
        node: format!("n:{index}"),
        id: field(node, "shortName").as_str().map(str::to_owned),
        name: names.join("."),
        keyword: keyword(node),
    }
}

/// Indexes of an axis with their keyword: keywords by first appearance, members in axis order.
fn grouped(entries: &[Entry], shown: impl IntoIterator<Item = usize>) -> Vec<(String, Vec<usize>)> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for index in shown {
        let keyword = &entries[index].keyword;
        match groups.iter_mut().find(|(other, _)| other == keyword) {
            Some((_, members)) => members.push(index),
            None => groups.push((keyword.clone(), vec![index])),
        }
    }
    groups
}

/// How many relationships `marks` show, each counted once however many marks it has.
fn count<'a>(marks: impl IntoIterator<Item = &'a Mark>) -> usize {
    marks
        .into_iter()
        .map(|mark| mark.relationship)
        .collect::<BTreeSet<_>>()
        .len()
}

const HEADER_SIZE: f64 = 11.5;
const ID_SIZE: f64 = 11.0;
const MARK_SIZE: f64 = 11.0;
const CELL_WIDTH: f64 = 44.0;
const CELL_HEIGHT: f64 = 28.0;
const PAD_X: f64 = 10.0;
const HEADER_PAD_Y: f64 = 8.0;
const ROW_LABEL_MAX: f64 = 320.0;
const COLUMN_LABEL_MAX: f64 = 260.0;
const MARK_PAD_X: f64 = 6.0;
const MARK_HEIGHT: f64 = 24.0;
const MARK_GAP: f64 = 2.0;
/// Between the arrow and the text of a mark.
const INNER_GAP: f64 = 4.0;
const GROUP_HEIGHT: f64 = 22.0;
const ID_GAP: f64 = 8.0;
const LINE_HEIGHT: f64 = 18.0;
/// A legend is not wrapped to a table narrower than this.
const LEGEND_WIDTH: f64 = 320.0;

struct Pen<'a> {
    palette: &'a Palette,
    fills: Vec<Element>,
    rules: Vec<Element>,
    over: Vec<Element>,
}

impl Pen<'_> {
    fn line(&mut self, from: (f64, f64), to: (f64, f64), stroke: &str, width: f64) {
        self.rules.push(
            Element::new("line")
                .attr_f("x1", from.0)
                .attr_f("y1", from.1)
                .attr_f("x2", to.0)
                .attr_f("y2", to.1)
                .style("stroke", stroke)
                .style("stroke-width", format!("{}px", n(width))),
        );
    }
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
        .style("font-size", format!("{}px", n(size)))
        .style("fill", fill)
        .text(content)
}

/// The baseline that centres text of `size` in a box.
fn baseline(y: f64, height: f64, size: f64) -> f64 {
    y + (height - size) / 2.0 + size * 0.8
}

/// The room `content` needs. The shared estimate is one for bold text; a table of regular text
/// measured with it is mostly empty.
fn text_width(content: &str, size: f64) -> f64 {
    estimated_text_width(content, size) * 0.85
}

/// `content` cut to `width` with an ellipsis.
fn fit(content: &str, width: f64, size: f64) -> String {
    // The widest name sets the width, so it comes back here with nothing to spare.
    let width = width + 0.01;
    if text_width(content, size) <= width {
        return content.to_owned();
    }
    let mut cut: Vec<char> = content.chars().collect();
    while cut.len() > 1 {
        cut.pop();
        let shown = format!("{}…", cut.iter().collect::<String>());
        if text_width(&shown, size) <= width {
            return shown;
        }
    }
    format!("{}…", cut.iter().collect::<String>())
}

/// The width and height of a mark's arrow.
fn arrow_size(points: Points) -> Option<(f64, f64)> {
    match points {
        Points::Row => Some((5.0, 8.0)),
        Points::Column => Some((8.0, 5.0)),
        Points::Neither => None,
    }
}

fn mark_width(mark: &Mark) -> f64 {
    arrow_size(mark.points).map_or(0.0, |(width, _)| width + INNER_GAP)
        + estimated_text_width(&mark_label(mark), MARK_SIZE) * 0.9
}

/// `sat ✓`: the abbreviation, and what the values say of it.
fn mark_label(mark: &Mark) -> String {
    let short = kind_short(&mark.kind);
    match mark.claim {
        Some(claim) => format!("{short} {}", claim.sign()),
        None => short,
    }
}

/// `→ satisfy (holds)`, the arrow from the row to the column.
fn mark_words(mark: &Mark) -> String {
    let arrow = match mark.points {
        Points::Column => "→ ",
        Points::Row => "← ",
        Points::Neither => "",
    };
    let claim = mark
        .claim
        .map_or_else(String::new, |claim| format!(" ({})", claim.words()));
    format!("{arrow}{}{claim}", kind_label(&mark.kind))
}

fn entry_words(entry: &Entry) -> String {
    match &entry.id {
        Some(id) => format!("{id} {}", entry.name),
        None => entry.name.clone(),
    }
}

/// A mark's band: tinted in its kind's colour, solid red when the values contradict it, and only
/// an outline when it is a negated claim.
fn draw_mark(mark: &Mark, band: (f64, f64, f64, f64), palette: &Palette) -> Vec<Element> {
    let (left, top, width, height) = band;
    let contradicted = mark.claim == Some(Claim::DoesNotHold);
    let color = if contradicted {
        palette.unmet_fill
    } else {
        kind_color(&mark.kind, palette)
    };
    let ink = if contradicted {
        palette.unmet_text
    } else {
        color
    };
    let face = if !contradicted && mark.kind == "not-satisfy" {
        rect(
            left + 0.75,
            top + 0.75,
            width - 1.5,
            height - 1.5,
            palette.fill,
        )
        .attr("class", "grid-relationship-matrix-mark negated")
        .style("stroke", color)
        .style("stroke-width", "1.5px")
    } else {
        rect(left, top, width, height, color)
            .attr(
                "class",
                if contradicted {
                    "grid-relationship-matrix-mark contradicted"
                } else {
                    "grid-relationship-matrix-mark"
                },
            )
            .style("fill-opacity", if contradicted { "1" } else { "0.17" })
    };
    let mut parts = vec![face];
    let mut x = left + (width - mark_width(mark)) / 2.0;
    let middle = top + height / 2.0;
    if let Some((arrow_width, arrow_height)) = arrow_size(mark.points) {
        let points = if mark.points == Points::Row {
            [
                (x, middle),
                (x + arrow_width, middle - arrow_height / 2.0),
                (x + arrow_width, middle + arrow_height / 2.0),
            ]
        } else {
            [
                (x + arrow_width / 2.0, middle - arrow_height / 2.0),
                (x + arrow_width, middle + arrow_height / 2.0),
                (x, middle + arrow_height / 2.0),
            ]
        };
        parts.push(
            Element::new("polygon")
                .attr(
                    "points",
                    points
                        .iter()
                        .map(|(x, y)| format!("{},{}", n(*x), n(*y)))
                        .collect::<Vec<_>>()
                        .join(" "),
                )
                .style("fill", ink),
        );
        x += arrow_width + INNER_GAP;
    }
    parts.push(
        text(
            &mark_label(mark),
            x,
            baseline(top, height, MARK_SIZE),
            MARK_SIZE,
            ink,
        )
        .style("font-weight", "600"),
    );
    parts
}

/// The abbreviations and signs `marks` use, in words, on lines of at most `width`.
fn legend(marks: &[&Mark], width: f64) -> Vec<String> {
    let rank = |key: &str| {
        KINDS
            .iter()
            .position(|kind| kind.key == key)
            .unwrap_or(KINDS.len())
    };
    let mut kinds = marks
        .iter()
        .map(|mark| mark.kind.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    kinds.sort_by_key(|key| rank(key));
    let mut words = kinds
        .into_iter()
        .filter(|key| kind_short(key) != kind_label(key))
        .map(|key| format!("{} = {}", kind_short(key), kind_label(key)))
        .collect::<Vec<_>>();
    for claim in [Claim::Holds, Claim::DoesNotHold, Claim::NotDecided] {
        if marks.iter().any(|mark| mark.claim == Some(claim)) {
            words.push(format!("{} {}", claim.sign(), claim.words()));
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for word in words {
        match lines.last_mut() {
            Some(line) if text_width(&format!("{line} · {word}"), HEADER_SIZE) <= width => {
                line.push_str(" · ");
                line.push_str(&word);
            }
            _ => lines.push(word),
        }
    }
    lines
}

/// The matrix in the view's frame, and the extent it covers.
pub(crate) fn render(
    matrix: &Matrix,
    title: &str,
    theme: &Theme,
) -> (Element, (f64, f64, f64, f64)) {
    let palette = if theme.color_scheme == "dark" {
        &DARK
    } else {
        &LIGHT
    };
    // Typing and specialization are shown only where nothing traces.
    let traces = matrix.marks.iter().any(|mark| is_trace(&mark.kind));
    let marks = matrix
        .marks
        .iter()
        .filter(|mark| !traces || is_trace(&mark.kind))
        .collect::<Vec<_>>();
    // An element with no relationship is listed as the product lists it; one the matrix leaves
    // the relationships of out has nothing to be listed for, unless its axis is complete.
    let shown = |entries: &[Entry], at: fn(&Mark) -> usize| {
        (0..entries.len())
            .filter(|index| {
                matrix.complete
                    || marks.iter().any(|mark| at(mark) == *index)
                    || !matrix.marks.iter().any(|mark| at(mark) == *index)
            })
            .collect::<Vec<_>>()
    };
    let row_groups = grouped(&matrix.rows, shown(&matrix.rows, |mark| mark.row));
    let column_groups = grouped(&matrix.columns, shown(&matrix.columns, |mark| mark.column));
    let columns = column_groups
        .iter()
        .flat_map(|(_, members)| members.iter().copied())
        .collect::<Vec<_>>();
    let rows = row_groups
        .iter()
        .flat_map(|(_, members)| members.iter().copied())
        .collect::<Vec<_>>();
    let mut cells: HashMap<(usize, usize), Vec<&Mark>> = HashMap::new();
    for mark in &marks {
        cells.entry((mark.row, mark.column)).or_default().push(mark);
    }
    let cell = |row: usize, column: usize| {
        cells
            .get(&(row, column))
            .map(Vec::as_slice)
            .unwrap_or_default()
    };

    // A column is as wide as its widest mark, a row as tall as its fullest cell.
    let id_width = rows
        .iter()
        .filter_map(|row| matrix.rows[*row].id.as_deref())
        .map(|id| text_width(id, ID_SIZE))
        .fold(0.0_f64, f64::max);
    let id_column = if id_width > 0.0 {
        id_width + ID_GAP
    } else {
        0.0
    };
    let name_width = rows
        .iter()
        .map(|row| text_width(&matrix.rows[*row].name, HEADER_SIZE))
        .fold(text_width("Traces", HEADER_SIZE), f64::max);
    let label_width = (id_column + name_width).min(ROW_LABEL_MAX) + 2.0 * PAD_X;
    let mut widths = columns
        .iter()
        .map(|column| {
            rows.iter()
                .flat_map(|row| cell(*row, *column))
                .map(|mark| mark_width(mark) + 2.0 * (MARK_PAD_X + MARK_GAP))
                .fold(CELL_WIDTH, f64::max)
                .ceil()
        })
        .collect::<Vec<_>>();
    // A group's keyword needs its room too: the group's last column takes what is missing.
    let mut end = 0;
    for (keyword, members) in &column_groups {
        let start = end;
        end += members.len();
        let room = widths[start..end].iter().sum::<f64>();
        let needed = (text_width(keyword, HEADER_SIZE) + 2.0 * MARK_PAD_X).ceil();
        widths[end - 1] += (needed - room).max(0.0);
    }

    let (left, legend_top) = (0.0, 0.0);
    let mut edges = vec![left + label_width];
    for width in &widths {
        edges.push(edges[edges.len() - 1] + width);
    }
    let count_x = edges[edges.len() - 1];
    let right = count_x + CELL_WIDTH;
    let width = right - left;

    let legend = legend(&marks, width.max(LEGEND_WIDTH));
    let mut notes = Vec::new();
    if matrix.complete {
        for (expose, axis, entries) in [
            ("first", "rows", &matrix.rows),
            ("second", "columns", &matrix.columns),
        ] {
            if entries.is_empty() {
                notes.push(format!(
                    "The {expose} expose gives no {axis}. Packages and relationships such as a dependency are never {axis}."
                ));
            }
        }
    }
    let mut root = Element::new("g").attr("class", "viz-root");
    let mut top = legend_top;
    let mut legend_width = 0.0_f64;
    let lines = legend
        .iter()
        .map(|line| (line, "grid-relationship-matrix-legend"));
    let notes = notes
        .iter()
        .map(|note| (note, "grid-relationship-matrix-note"));
    for (line, class) in lines.chain(notes) {
        root = root.child(
            text(
                line,
                left,
                baseline(top, LINE_HEIGHT, HEADER_SIZE),
                HEADER_SIZE,
                theme.text_secondary,
            )
            .attr("class", class),
        );
        legend_width = legend_width.max(text_width(line, HEADER_SIZE));
        top += LINE_HEIGHT;
    }
    if top > legend_top {
        top += HEADER_PAD_Y;
    }

    let name_height = columns
        .iter()
        .map(|column| {
            let entry = &matrix.columns[*column];
            entry
                .id
                .as_deref()
                .map_or(0.0, |id| text_width(id, ID_SIZE) + INNER_GAP)
                + text_width(&entry.name, HEADER_SIZE)
        })
        .fold(60.0_f64, f64::max)
        .min(COLUMN_LABEL_MAX)
        + 2.0 * HEADER_PAD_Y;
    let head_height = GROUP_HEIGHT + name_height;
    let bands = row_groups.len() > 1;
    let height_of = |row: usize| {
        let most = columns
            .iter()
            .map(|column| cell(row, *column).len())
            .max()
            .unwrap_or(0) as f64;
        CELL_HEIGHT.max(most * MARK_HEIGHT + (most + 1.0) * MARK_GAP)
    };
    let body_height = rows.iter().map(|row| height_of(*row)).sum::<f64>()
        + if bands {
            row_groups.len() as f64 * GROUP_HEIGHT
        } else {
            0.0
        };
    let bottom = top + head_height + body_height + CELL_HEIGHT;

    let mut pen = Pen {
        palette,
        fills: vec![
            rect(left, top, width, bottom - top, palette.fill).style("stroke", palette.strong_rule),
            rect(left, top, width, head_height, palette.header_fill),
            rect(
                left,
                bottom - CELL_HEIGHT,
                width,
                CELL_HEIGHT,
                palette.header_fill,
            ),
        ],
        rules: Vec::new(),
        over: Vec::new(),
    };

    let totals = columns
        .iter()
        .map(|column| {
            count(
                marks
                    .iter()
                    .copied()
                    .filter(|mark| mark.column == *column && rows.contains(&mark.row)),
            )
        })
        .collect::<Vec<_>>();
    for (position, column) in columns.iter().enumerate() {
        let entry = &matrix.columns[*column];
        let gap = matrix.complete && totals[position] == 0;
        let ink = |plain: &'static str| if gap { palette.gap_text } else { plain };
        let y = top + GROUP_HEIGHT;
        if gap {
            pen.fills.push(
                rect(
                    edges[position],
                    y,
                    widths[position],
                    name_height,
                    palette.gap_fill,
                )
                .attr("class", "grid-relationship-matrix-gap"),
            );
        }
        let x = edges[position] + widths[position] / 2.0 + HEADER_SIZE * 0.35;
        let base = top + head_height - HEADER_PAD_Y;
        let mut label = Element::new("text")
            .attr_f("x", x)
            .attr_f("y", base)
            .attr("transform", format!("rotate(-90 {} {})", n(x), n(base)))
            .style("font-size", format!("{}px", n(HEADER_SIZE)))
            .child(Element::new("title").text(entry_words(entry)));
        let mut name = Element::new("tspan")
            .attr("class", "grid-relationship-matrix-column")
            .attr("data-node-id", entry.node.clone())
            .style("fill", ink(palette.header_text));
        let mut id_room = 0.0;
        if let Some(id) = &entry.id {
            label = label.child(
                Element::new("tspan")
                    .attr("class", "grid-relationship-matrix-id")
                    .style("font-size", format!("{}px", n(ID_SIZE)))
                    .style("fill", ink(palette.id_text))
                    .text(id),
            );
            name = name.attr_f("dx", INNER_GAP);
            id_room = text_width(id, ID_SIZE) + INNER_GAP;
        }
        let room = name_height - 2.0 * HEADER_PAD_Y - id_room;
        label = label.child(name.text(fit(&entry.name, room, HEADER_SIZE)));
        pen.over.push(label);
        pen.line(
            (edges[position], y),
            (edges[position], bottom),
            palette.rule,
            1.0,
        );
    }
    pen.line(
        (left + label_width, top + GROUP_HEIGHT),
        (right, top + GROUP_HEIGHT),
        palette.rule,
        1.0,
    );
    let mut end = 0;
    for (keyword, members) in &column_groups {
        let start = end;
        end += members.len();
        pen.over.push(
            text(
                keyword,
                (edges[start] + edges[end]) / 2.0,
                baseline(top, GROUP_HEIGHT, HEADER_SIZE),
                HEADER_SIZE,
                palette.muted,
            )
            .attr("text-anchor", "middle"),
        );
        pen.line(
            (edges[start], top),
            (edges[start], bottom),
            palette.strong_rule,
            2.0,
        );
    }
    pen.line((count_x, top), (count_x, bottom), palette.strong_rule, 1.0);
    let traces_x = count_x + CELL_WIDTH / 2.0 + 4.0;
    let traces_y = top + head_height - HEADER_PAD_Y;
    pen.over.push(
        text("Traces", traces_x, traces_y, HEADER_SIZE, palette.muted).attr(
            "transform",
            format!("rotate(-90 {} {})", n(traces_x), n(traces_y)),
        ),
    );

    let mut y = top + head_height;
    for (keyword, members) in &row_groups {
        if bands {
            // The band covers the column rules: it belongs to no column.
            pen.over
                .push(rect(left, y, width, GROUP_HEIGHT, palette.header_fill));
            pen.over.push(text(
                keyword,
                left + PAD_X,
                baseline(y, GROUP_HEIGHT, HEADER_SIZE),
                HEADER_SIZE,
                palette.muted,
            ));
            y += GROUP_HEIGHT;
        }
        for row in members {
            y = draw_row(
                &mut pen,
                matrix,
                *row,
                RowPlace {
                    left,
                    top: y,
                    height: height_of(*row),
                    label_width,
                    id_column,
                    edges: &edges,
                },
                &columns,
                &cell,
            );
        }
    }
    let foot = bottom - CELL_HEIGHT;
    pen.over.push(text(
        "Traces",
        left + PAD_X,
        baseline(foot, CELL_HEIGHT, HEADER_SIZE),
        HEADER_SIZE,
        palette.muted,
    ));
    for (position, total) in totals.iter().enumerate() {
        pen.over.push(
            text(
                &total.to_string(),
                (edges[position] + edges[position + 1]) / 2.0,
                baseline(foot, CELL_HEIGHT, HEADER_SIZE),
                HEADER_SIZE,
                if matrix.complete && *total == 0 {
                    palette.gap_text
                } else {
                    palette.muted
                },
            )
            .attr("class", "grid-relationship-matrix-count")
            .attr("text-anchor", "middle"),
        );
    }
    pen.line((left, foot), (right, foot), palette.strong_rule, 1.0);
    pen.line(
        (left, top + head_height),
        (right, top + head_height),
        palette.strong_rule,
        1.0,
    );

    // Fills lie under the rules, marks and text over them.
    root = root.child(
        Element::new("g")
            .attr("class", "grid-relationship-matrix")
            .extend(pen.fills)
            .extend(pen.rules)
            .extend(pen.over),
    );
    let (frame, extent) = view_frame(
        title,
        (left, legend_top, right.max(left + legend_width), bottom),
        theme,
    );
    (root.prepend_child(frame), extent)
}

struct RowPlace<'a> {
    left: f64,
    top: f64,
    height: f64,
    label_width: f64,
    id_column: f64,
    /// The left edge of every column, and the right edge of the last.
    edges: &'a [f64],
}

/// One row: its element, its cells and its number of relationships. Returns where the next starts.
fn draw_row<'a>(
    pen: &mut Pen<'_>,
    matrix: &Matrix,
    row: usize,
    place: RowPlace<'_>,
    columns: &[usize],
    cell: &impl Fn(usize, usize) -> &'a [&'a Mark],
) -> f64 {
    let palette = pen.palette;
    let RowPlace {
        left,
        top,
        height,
        label_width,
        id_column,
        edges,
    } = place;
    let entry = &matrix.rows[row];
    let count_x = edges[edges.len() - 1];
    let related = count(
        columns
            .iter()
            .flat_map(|column| cell(row, *column))
            .copied(),
    );
    let gap = matrix.complete && related == 0;
    if gap {
        pen.fills.push(
            rect(left, top, label_width, height, palette.gap_fill)
                .attr("class", "grid-relationship-matrix-gap"),
        );
    }
    pen.line((left, top), (count_x + CELL_WIDTH, top), palette.rule, 1.0);
    let ink = |plain: &'static str| if gap { palette.gap_text } else { plain };
    let mut label = Element::new("g").child(Element::new("title").text(entry_words(entry)));
    if let Some(id) = &entry.id {
        label = label.child(
            text(
                id,
                left + PAD_X,
                baseline(top, height, ID_SIZE),
                ID_SIZE,
                ink(palette.id_text),
            )
            .attr("class", "grid-relationship-matrix-id"),
        );
    }
    let name_x = left + PAD_X + if entry.id.is_some() { id_column } else { 0.0 };
    pen.over.push(
        label.child(
            text(
                &fit(
                    &entry.name,
                    left + label_width - PAD_X - name_x,
                    HEADER_SIZE,
                ),
                name_x,
                baseline(top, height, HEADER_SIZE),
                HEADER_SIZE,
                ink(palette.header_text),
            )
            .attr("class", "grid-relationship-matrix-row")
            .attr("data-node-id", entry.node.clone()),
        ),
    );
    for (position, column) in columns.iter().enumerate() {
        let marks = cell(row, *column);
        let (x, right) = (edges[position], edges[position + 1]);
        let other = &matrix.columns[*column];
        let mut group = Element::new("g")
            .attr("class", "grid-relationship-matrix-cell")
            .attr("data-row-id", entry.node.clone())
            .attr("data-col-id", other.node.clone())
            // The cell's place in the product's grid, which is how an edit addresses it.
            .attr("data-row-index", row.to_string())
            .attr("data-column-index", column.to_string());
        if marks.is_empty() {
            // An empty cell can still be pointed at.
            group = group
                .child(rect(x, top, right - x, height, palette.fill).style("fill-opacity", "0"));
        } else {
            let edges = marks.iter().map(|mark| mark.edge.as_str());
            let words = marks.iter().map(|mark| mark_words(mark));
            group = group
                .attr("data-edge-ids", edges.collect::<Vec<_>>().join(" "))
                .child(Element::new("title").text(format!(
                    "{} × {}: {}",
                    entry_words(entry),
                    entry_words(other),
                    words.collect::<Vec<_>>().join(", ")
                )));
            let bands = marks.len() as f64;
            let band_height = (height - (bands + 1.0) * MARK_GAP) / bands;
            for (index, mark) in marks.iter().enumerate() {
                let band = (
                    x + MARK_GAP,
                    top + MARK_GAP + index as f64 * (band_height + MARK_GAP),
                    right - x - 2.0 * MARK_GAP,
                    band_height,
                );
                group = group.extend(draw_mark(mark, band, palette));
            }
        }
        pen.over.push(group);
    }
    pen.over.push(
        text(
            &related.to_string(),
            count_x + CELL_WIDTH / 2.0,
            baseline(top, height, HEADER_SIZE),
            HEADER_SIZE,
            ink(palette.muted),
        )
        .attr("class", "grid-relationship-matrix-count")
        .attr("text-anchor", "middle"),
    );
    top + height
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The panel and the drawing colour a relationship alike.
    #[test]
    fn the_palettes_are_the_panels_tokens() {
        let tokens = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../vscode/view-renderer/src/tokens.json");
        let tokens: Value =
            serde_json::from_str(&std::fs::read_to_string(tokens).expect("tokens.json")).unwrap();
        for (theme, palette) in [("light", &LIGHT), ("dark", &DARK)] {
            let grid = &tokens["themes"][theme]["grid"];
            for (token, color) in [
                ("fill", palette.fill),
                ("headerFill", palette.header_fill),
                ("headerText", palette.header_text),
                ("idText", palette.id_text),
                ("muted", palette.muted),
                ("rule", palette.rule),
                ("strongRule", palette.strong_rule),
                ("gapFill", palette.gap_fill),
                ("gapText", palette.gap_text),
                ("satisfy", palette.satisfy),
                ("unmetFill", palette.unmet_fill),
                ("unmetText", palette.unmet_text),
                ("verify", palette.verify),
                ("derivation", palette.derivation),
                ("refinement", palette.refinement),
                ("frame", palette.frame),
                ("allocate", palette.allocate),
                ("dependency", palette.dependency),
                ("structural", palette.structural),
            ] {
                assert_eq!(grid[token], color, "{theme} {token}");
            }
        }
    }
}
