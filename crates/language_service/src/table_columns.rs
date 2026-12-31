//! Writes the columns a person chose for a table.
//!
//! The model says where the columns are declared (`edits().plan_table_columns`) and the syntax
//! tree where each one is written. This module puts the chosen ones there. It changes columns
//! only: a column that stays keeps its text and its comments letter by letter, whoever wrote it,
//! and so does everything else in the rendering.

use sysml_query::resolved_slice::{
    ChosenTableColumn, PublishedModel, SourceLocation, SymbolId, TableColumnDeclaration,
    TableColumnsPlan, TableRendering, TextPosition, TextRange,
};
use sysml_query::syntax::{ParsedSource, SyntaxRendering, SyntaxService};
use url::Url;

use crate::dto::TextEditDto;
use crate::model_editing::{ModelEditError, Sources};
use crate::workspace::WorkspaceSnapshot;

/// One column of the table as chosen, in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnChoice {
    pub source: ChosenTableColumn,
    pub title: String,
}

/// Which text a change of columns goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnsScope {
    /// The view's own `render`, so that no other view changes.
    View,
    /// The `rendering` the view uses, for every view that uses it.
    Rendering,
}

/// Why a title cannot be used, for the column at `column` of the choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleProblem {
    pub column: usize,
    pub message: String,
}

/// The text that declares the chosen columns, and the edits that write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnsEdit {
    /// Empty when the table has exactly these columns already.
    pub edits: Vec<TextEditDto>,
    pub document: Url,
    /// The declaration that changes, as whole lines, and the line it starts on.
    pub before: String,
    pub after: String,
    pub line: u32,
    /// The line of `after` each chosen column is declared on.
    pub column_lines: Vec<u32>,
}

/// The places a table's columns can be written: `Rendering` only where the view uses a rendering
/// that holds all of them in a file of the project.
pub fn scopes(plan: &TableColumnsPlan) -> &'static [ColumnsScope] {
    match &plan.rendering {
        Some(rendering) if rendering.library.is_some() || !rendering.holds_columns => {
            &[ColumnsScope::View]
        }
        Some(rendering) if rendering.shared_by.is_empty() => &[ColumnsScope::Rendering],
        Some(_) => &[ColumnsScope::View, ColumnsScope::Rendering],
        None => &[ColumnsScope::View],
    }
}

/// What is wrong with the titles of `choice`. `fixed` are the titles of the columns the table has
/// of its own.
pub fn title_problems(
    model: &PublishedModel,
    plan: &TableColumnsPlan,
    choice: &[ColumnChoice],
    fixed: &[&str],
) -> Vec<TitleProblem> {
    let current = |source| match source {
        ChosenTableColumn::Declared(view) => model.symbol_name(view),
        ChosenTableColumn::Exposing(_) => None,
    };
    choice
        .iter()
        .enumerate()
        .filter_map(|(column, chosen)| {
            let title = chosen.title.as_str();
            let twice = choice
                .iter()
                .enumerate()
                .any(|(other, chosen)| other != column && chosen.title == title);
            let message = if twice {
                format!("Two columns cannot be called “{title}”.")
            } else if current(chosen.source) == Some(title) {
                return None;
            } else if title.trim().is_empty() || title.chars().any(char::is_control) {
                "A column needs a title of one line.".to_owned()
            } else if plan.taken_names.iter().any(|name| name.as_ref() == title) {
                format!("“{title}” is a name every rendering already has. Choose another.")
            } else if fixed.iter().any(|name| name.eq_ignore_ascii_case(title)) {
                format!("The table already has a {title} column.")
            } else {
                return None;
            };
            Some(TitleProblem { column, message })
        })
        .collect()
}

/// The first syntax error of the project's own files, sought in `preferred` before the others.
pub fn syntax_error(
    workspace: &impl WorkspaceSnapshot,
    preferred: &Url,
) -> Option<(Url, sysml_query::syntax::SyntaxRange)> {
    let mut documents = workspace.index_uris();
    documents.retain(|uri| !crate::uri::uri_under_any_library(uri, workspace.library_paths()));
    documents.sort_by_key(|uri| (uri != preferred, uri.to_string()));
    documents.into_iter().find_map(|uri| {
        let range = workspace.parsed(&uri)?.first_error()?.range()?;
        Some((uri, range))
    })
}

/// Write `choice` as the columns of the table that `plan` is about.
pub fn columns_edit(
    workspace: &impl WorkspaceSnapshot,
    plan: &TableColumnsPlan,
    choice: &[ColumnChoice],
    scope: ColumnsScope,
) -> Result<ColumnsEdit, ModelEditError> {
    if !scopes(plan).contains(&scope) {
        return Err(ModelEditError::new(
            "read-only",
            "The columns cannot be changed there.",
        ));
    }
    let model = workspace
        .published_model()
        .ok_or_else(ModelEditError::stale)?;
    let sources = Sources::new(workspace, model);
    let writer = Writer {
        model,
        sources: &sources,
        plan,
        choice,
    };
    match (scope, &plan.rendering) {
        (ColumnsScope::Rendering, Some(rendering)) => writer.in_rendering(rendering),
        _ => writer.in_view(),
    }
}

struct Writer<'a, W> {
    model: &'a PublishedModel,
    sources: &'a Sources<'a, W>,
    plan: &'a TableColumnsPlan,
    choice: &'a [ColumnChoice],
}

impl<W: WorkspaceSnapshot> Writer<'_, W> {
    fn in_rendering(&self, rendering: &TableRendering) -> Result<ColumnsEdit, ModelEditError> {
        self.in_place(
            rendering.symbol,
            rendering.declaration,
            rendering.declaration,
        )
    }

    fn in_view(&self) -> Result<ColumnsEdit, ModelEditError> {
        if self.unchanged() {
            return self.result(self.plan.view, Vec::new(), |_| None);
        }
        match (self.plan.render, self.plan.render_declaration) {
            (Some(render), Some(declaration)) => self.in_place(render, declaration, self.plan.view),
            _ => self.new_render(),
        }
    }

    /// Whether the choice is what the table has.
    fn unchanged(&self) -> bool {
        self.choice.len() == self.plan.columns.len()
            && self
                .choice
                .iter()
                .zip(&self.plan.columns)
                .all(|(chosen, column)| {
                    chosen.source == ChosenTableColumn::Declared(column.symbol)
                        && self.new_name(column, chosen).is_none()
                })
    }

    /// The name to write for `chosen`, when that is not the one `column` has.
    fn new_name(&self, column: &TableColumnDeclaration, chosen: &ColumnChoice) -> Option<String> {
        column.name?;
        (self.model.symbol_name(column.symbol) != Some(chosen.title.as_str()))
            .then(|| written_name(&chosen.title))
    }

    fn declared(&self, column: SymbolId) -> Result<&TableColumnDeclaration, ModelEditError> {
        self.plan
            .columns
            .iter()
            .find(|declared| declared.symbol == column)
            .ok_or_else(ModelEditError::stale)
    }

    /// Change the columns in the body of `home`, a rendering or the view's own `render`. A column
    /// declared elsewhere is copied into it.
    fn in_place(
        &self,
        home: SymbolId,
        declaration: SourceLocation,
        shown: SourceLocation,
    ) -> Result<ColumnsEdit, ModelEditError> {
        let text = self.sources.text(declaration.document)?;
        let (written, extent) = self.rendering_at(declaration)?;
        let body = Body::new(text, extent, &written, |range| {
            self.sources.byte_range(SourceLocation {
                range,
                ..declaration
            })
        })?;

        let mut columns = Vec::new();
        for column in self
            .plan
            .columns
            .iter()
            .filter(|column| column.owner == home)
        {
            let member = body
                .member_of(self.sources.byte_range(column.declaration)?)
                .ok_or_else(ModelEditError::stale)?;
            let kept = self
                .choice
                .iter()
                .any(|chosen| chosen.source == ChosenTableColumn::Declared(column.symbol));
            if column.referenced && !kept {
                return Err(ModelEditError::new(
                    "referenced",
                    "Another element refers to a column you removed. Change that element first.",
                ));
            }
            columns.push(member);
        }
        columns.sort_unstable();
        let borrowed = self.plan.columns.iter().any(|column| column.owner != home);

        let mut pieces = Vec::new();
        for chosen in self.choice {
            pieces.push(match chosen.source {
                ChosenTableColumn::Exposing(feature) => {
                    Piece::new(self.new_column(home, feature, chosen)?)
                }
                ChosenTableColumn::Declared(symbol) => {
                    let column = self.declared(symbol)?;
                    if column.owner == home {
                        let member = body
                            .member_of(self.sources.byte_range(column.declaration)?)
                            .ok_or_else(ModelEditError::stale)?;
                        Piece {
                            member: Some(member),
                            text: self.kept(column, chosen, text, body.members[member])?,
                            lead: lines_between(
                                text,
                                body.members[member].0,
                                self.sources.byte_range(column.declaration)?.0,
                            ),
                        }
                    } else {
                        self.copied(home, column, chosen, &body.member_indent)?
                    }
                }
            });
        }

        let mut replacements = Vec::new();
        if borrowed {
            // The view no longer takes its columns from the rendering it names, so it names the
            // library's table, which has none.
            let reference = written.reference.ok_or_else(|| {
                ModelEditError::new(
                    "inherited",
                    "The view takes its columns from a rendering it specializes. Change them there.",
                )
            })?;
            replacements.push((
                self.sources.byte_range(SourceLocation {
                    range: reference,
                    ..declaration
                })?,
                self.table_path()?,
            ));
        }
        let rewritten = body.rewrite(&columns, &pieces);
        let starts = rewritten.starts;
        let at = rewritten.range.0;
        replacements.push((rewritten.range, rewritten.text));
        self.result(shown, replacements, |shifted| {
            let start = shifted(at);
            let places = starts.iter().map(|offset| start + offset);
            Some(places.zip(pieces.iter().map(|piece| piece.lead)).collect())
        })
    }

    /// How the view names the library's table.
    fn table_path(&self) -> Result<String, ModelEditError> {
        self.model
            .edits()
            .table_column_path(self.plan.symbol, self.plan.table)
            .map(String::from)
            .ok_or_else(|| {
                ModelEditError::new("ambiguous", "The library's table cannot be named here.")
            })
    }

    /// Give a view that inherits its rendering a `render` of its own with the chosen columns.
    fn new_render(&self) -> Result<ColumnsEdit, ModelEditError> {
        let view = self.plan.view;
        let table = self.table_path()?;
        let mut statement = format!("render {table} {{");
        let mut starts = Vec::new();
        let mut leads = Vec::new();
        for chosen in self.choice {
            statement.push_str("\n    ");
            starts.push(statement.len());
            let piece = match chosen.source {
                ChosenTableColumn::Exposing(feature) => {
                    Piece::new(self.new_column(self.plan.symbol, feature, chosen)?)
                }
                ChosenTableColumn::Declared(symbol) => {
                    self.copied(self.plan.symbol, self.declared(symbol)?, chosen, "    ")?
                }
            };
            leads.push(piece.lead);
            statement.push_str(&piece.text);
        }
        statement.push_str("\n}");
        if self.choice.is_empty() {
            statement = format!("render {table};");
        }
        let text = self.sources.text(view.document)?;
        let declaration = self
            .sources
            .parsed(view.document)?
            .declaration_starting_at(view.range.start)
            .ok_or_else(ModelEditError::stale)?;
        let (range, inserted) = match declaration.body_range {
            Some(body) => crate::source_edit::last_member_insertion(text, &body, &statement)
                .map(|(at, text)| (TextRange::new(at, at), text)),
            None => crate::source_edit::semicolon_body_insertion(text, view.range, &statement),
        }
        .ok_or_else(ModelEditError::stale)?;
        let range = self.sources.byte_range(SourceLocation { range, ..view })?;
        // Every line of the statement was indented alike.
        let first = statement.lines().next().unwrap_or_default();
        let before = inserted.find(first).unwrap_or_default();
        let lines = starts
            .iter()
            .map(|start| statement[..*start].matches('\n').count())
            .collect::<Vec<_>>();
        let starts = lines
            .iter()
            .map(|line| {
                before
                    + inserted[before..]
                        .match_indices('\n')
                        .nth(line - 1)
                        .map_or(0, |(at, _)| at + 1)
            })
            .collect::<Vec<_>>();
        self.result(view, vec![(range, inserted)], |shifted| {
            let start = shifted(range.0);
            let places = starts.iter().map(|offset| start + offset);
            Some(places.zip(leads.iter().copied()).collect())
        })
    }

    fn new_column(
        &self,
        scope: SymbolId,
        feature: SymbolId,
        chosen: &ColumnChoice,
    ) -> Result<String, ModelEditError> {
        let path = self
            .model
            .edits()
            .table_column_path(scope, feature)
            .ok_or_else(|| {
                ModelEditError::new("unresolved", "The attribute has no name to refer to it by.")
            })?;
        Ok(format!(
            "view {} ordered :> columnView {{ expose {path}; }}",
            written_name(&chosen.title)
        ))
    }

    /// The text of a column that stays where it is declared, renamed when its title changed.
    fn kept(
        &self,
        column: &TableColumnDeclaration,
        chosen: &ColumnChoice,
        text: &str,
        extent: (usize, usize),
    ) -> Result<String, ModelEditError> {
        let mut changes = Vec::new();
        if let (Some(name), Some(written)) = (column.name, self.new_name(column, chosen)) {
            if column.referenced {
                return Err(ModelEditError::new(
                    "referenced",
                    "Another element refers to a column you renamed. Rename it in the model.",
                ));
            }
            changes.push((quoted(text, self.sources.byte_range(name)?), written));
        }
        Ok(replaced(text, extent, changes))
    }

    /// The text of a column declared elsewhere, to be written inside `scope` at `indent`: what it
    /// exposes is named from there.
    fn copied(
        &self,
        scope: SymbolId,
        column: &TableColumnDeclaration,
        chosen: &ColumnChoice,
        indent: &str,
    ) -> Result<Piece, ModelEditError> {
        let owner = self
            .plan
            .rendering
            .as_ref()
            .filter(|rendering| rendering.symbol == column.owner)
            .map(|rendering| rendering.declaration);
        let document = column.declaration.document;
        let text = self
            .model
            .source_text(document)
            .ok_or_else(ModelEditError::stale)?;
        let offset = |range: TextRange| byte_range(text, range).ok_or_else(ModelEditError::stale);
        let declared = offset(column.declaration.range)?;
        // With its comments where the rendering that holds it is at hand.
        let extent = match owner.map(|owner| self.rendering_at(owner)) {
            Some(Ok((rendering, _))) => rendering
                .members
                .iter()
                .find(|member| {
                    offset(member.range)
                        .is_ok_and(|(start, end)| start <= declared.0 && declared.1 <= end)
                })
                .map(|member| offset(member.with_comments))
                .transpose()?
                .unwrap_or(declared),
            _ => declared,
        };
        let mut changes = Vec::new();
        if let (Some(name), Some(written)) = (column.name, self.new_name(column, chosen)) {
            changes.push((quoted(text, offset(name.range)?), written));
        }
        for (expose, target) in &column.exposes {
            let expose = offset(expose.range)?;
            let path = self
                .model
                .edits()
                .table_column_path(scope, *target)
                .ok_or_else(ModelEditError::stale)?;
            if !text[expose.0..expose.1].contains(path.as_ref()) {
                changes.push((expose, format!("expose {path};")));
            }
        }
        changes.sort();
        let old_indent = indent_before(text, extent.0);
        let copy = replaced(text, extent, changes)
            .split('\n')
            .enumerate()
            .map(|(line, content)| match content.strip_prefix(old_indent) {
                Some(content) if line > 0 => format!("{indent}{content}"),
                _ => content.to_owned(),
            })
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Piece {
            lead: lines_between(text, extent.0, declared.0),
            ..Piece::new(copy)
        })
    }

    /// The syntax of the rendering declared at `declaration`, and its extent.
    fn rendering_at(
        &self,
        declaration: SourceLocation,
    ) -> Result<(SyntaxRendering, (usize, usize)), ModelEditError> {
        let text = self
            .model
            .source_text(declaration.document)
            .ok_or_else(ModelEditError::stale)?;
        let parsed = self.sources.parsed(declaration.document).or_else(|_| {
            // A library the editor does not hold: its text is all there is.
            Ok::<ParsedSource, ModelEditError>(SyntaxService::new().parse_text(text))
        })?;
        let rendering = parsed
            .rendering_starting_at(declaration.range.start)
            .ok_or_else(ModelEditError::stale)?;
        let extent = byte_range(text, declaration.range).ok_or_else(ModelEditError::stale)?;
        Ok((rendering, extent))
    }

    /// The edits for `replacements` in the document of `shown`, and that declaration before and
    /// after them. `starts` gives where the text of each column starts in the new text, with the
    /// lines of comments in it, from a function that moves an offset of the old text to the new one.
    fn result(
        &self,
        shown: SourceLocation,
        mut replacements: Vec<((usize, usize), String)>,
        starts: impl FnOnce(&dyn Fn(usize) -> usize) -> Option<Vec<(usize, u32)>>,
    ) -> Result<ColumnsEdit, ModelEditError> {
        let text = self.sources.text(shown.document)?;
        replacements.sort_by_key(|(range, _)| *range);
        let after = replaced(text, (0, text.len()), replacements.clone());
        let shifted = |offset: usize| {
            replacements
                .iter()
                .filter(|((_, end), _)| *end <= offset)
                .fold(offset, |at, ((start, end), text)| {
                    at + text.len() - (end - start)
                })
        };
        let first = shown.range.start.line;
        let added = after.matches('\n').count() as i64 - text.matches('\n').count() as i64;
        let last = shown.range.end.line;
        let lines = |text: &str, last: u32| {
            text.split('\n')
                .skip(first as usize)
                .take((last - first) as usize + 1)
                .collect::<Vec<_>>()
                .join("\n")
        };
        let column_lines = match starts(&shifted) {
            Some(starts) => starts
                .into_iter()
                .map(|(start, lead)| (line_of(&after, start) + lead).saturating_sub(first))
                .collect(),
            // Nothing changes: each column is where it is declared.
            None => self
                .plan
                .columns
                .iter()
                .map(|column| column.declaration.range.start.line.saturating_sub(first))
                .collect(),
        };
        let edits = self.sources.text_edits(
            replacements
                .into_iter()
                .filter_map(|(range, new)| {
                    let ((start, end), new) = smallest(text, range, &new)?;
                    let range = TextRange::new(position(text, start), position(text, end));
                    Some((SourceLocation { range, ..shown }, new.to_owned()))
                })
                .collect(),
        )?;
        Ok(ColumnsEdit {
            edits,
            document: self.sources.uri(shown.document)?,
            before: lines(text, last),
            after: lines(
                &after,
                (i64::from(last) + added).max(i64::from(first)) as u32,
            ),
            line: first,
            column_lines,
        })
    }
}

/// `title` as a declaration writes it: quoted unless it is a basic name that is not a keyword.
pub(crate) fn written_name(title: &str) -> String {
    let mut characters = title.chars();
    let basic = characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_');
    if basic && !crate::keywords::is_reserved_keyword(title) {
        return title.to_owned();
    }
    let mut quoted = String::with_capacity(title.len() + 2);
    quoted.push('\'');
    for character in title.chars() {
        if matches!(character, '\'' | '\\') {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('\'');
    quoted
}

/// A name in the text with the quotes it is written in.
fn quoted(text: &str, (start, end): (usize, usize)) -> (usize, usize) {
    if text[..start].ends_with('\'') && text[end..].starts_with('\'') {
        (start - 1, end + 1)
    } else {
        (start, end)
    }
}

/// A column to write: one that is in the body, or one that is new there.
struct Piece {
    member: Option<usize>,
    text: String,
    /// How many lines of comments come before the declaration in `text`.
    lead: u32,
}

impl Piece {
    fn new(text: String) -> Self {
        Self {
            member: None,
            text,
            lead: 0,
        }
    }
}

/// The body of a rendering, in byte offsets of its document.
struct Body<'t> {
    text: &'t str,
    /// `{` to `}`, or the `;`.
    extent: (usize, usize),
    braced: bool,
    /// Each member with its comments.
    members: Vec<(usize, usize)>,
    /// The indentation of the line the declaration starts on, and of the lines in its body.
    indent: String,
    member_indent: String,
}

/// A new body, with where each piece starts in it.
#[derive(Debug, PartialEq, Eq)]
struct Rewritten {
    range: (usize, usize),
    text: String,
    starts: Vec<usize>,
}

impl<'t> Body<'t> {
    fn new(
        text: &'t str,
        declaration: (usize, usize),
        rendering: &SyntaxRendering,
        offsets: impl Fn(TextRange) -> Result<(usize, usize), ModelEditError>,
    ) -> Result<Self, ModelEditError> {
        let members = rendering
            .members
            .iter()
            .map(|member| offsets(member.with_comments))
            .collect::<Result<Vec<_>, _>>()?;
        let indent = indent_before(text, declaration.0).to_owned();
        let member_indent = members
            .iter()
            .find(|(start, _)| starts_line(text, *start))
            .map(|(start, _)| indent_before(text, *start).to_owned())
            .unwrap_or_else(|| {
                let step = if indent.contains('\t') { "\t" } else { "    " };
                format!("{indent}{step}")
            });
        Ok(Self {
            text,
            extent: offsets(rendering.body)?,
            braced: rendering.braced,
            members,
            indent,
            member_indent,
        })
    }

    /// The member that holds the declaration at `declaration`.
    fn member_of(&self, declaration: (usize, usize)) -> Option<usize> {
        self.members
            .iter()
            .position(|(start, end)| *start <= declaration.0 && declaration.1 <= *end)
    }

    /// The body with `pieces` in place of the members `columns`, in source order. Each piece
    /// takes the place of a column that was there, so whatever is written between them stays.
    fn rewrite(&self, columns: &[usize], pieces: &[Piece]) -> Rewritten {
        let same = columns.len() == pieces.len()
            && pieces
                .iter()
                .zip(columns)
                .all(|(piece, column)| piece.member == Some(*column));
        let own_lines = |member: &usize| {
            let (start, end) = self.members[*member];
            starts_line(self.text, start) && ends_line(self.text, end)
        };
        let closes_line = self.braced && starts_line(self.text, self.extent.1 - 1);
        let rewritten = if same || (!columns.is_empty() && columns.iter().all(own_lines)) {
            self.in_slots(columns, pieces)
        } else if columns.is_empty() && closes_line {
            self.before_the_end(pieces)
        } else {
            self.on_lines(columns, pieces)
        };
        // The text runs from brace to brace.
        let empty = self.braced
            && rewritten.text[1..rewritten.text.len() - 1]
                .trim()
                .is_empty();
        if !(pieces.is_empty() && empty) {
            return rewritten;
        }
        let (start, end) = self.extent;
        Rewritten {
            range: (self.text[..start].trim_end().len(), end),
            text: ";".to_owned(),
            starts: Vec::new(),
        }
    }

    fn in_slots(&self, columns: &[usize], pieces: &[Piece]) -> Rewritten {
        let mut out = String::new();
        let mut starts = Vec::new();
        let mut at = self.extent.0;
        for (slot, column) in columns.iter().enumerate() {
            let (start, end) = self.members[*column];
            let Some(piece) = pieces.get(slot) else {
                // The whole lines go.
                let from = self.text[..start].rfind('\n').map_or(0, |line| line + 1);
                out.push_str(&self.text[at..from.max(at)]);
                at = self.text[end..]
                    .find('\n')
                    .map_or(end, |line| end + line + 1);
                continue;
            };
            out.push_str(&self.text[at..start]);
            starts.push(out.len());
            out.push_str(&piece.text);
            at = end;
            if slot + 1 == columns.len() {
                for piece in &pieces[columns.len()..] {
                    out.push('\n');
                    out.push_str(&self.member_indent);
                    starts.push(out.len());
                    out.push_str(&piece.text);
                }
            }
        }
        out.push_str(&self.text[at..self.extent.1]);
        Rewritten {
            range: self.extent,
            text: out,
            starts,
        }
    }

    fn before_the_end(&self, pieces: &[Piece]) -> Rewritten {
        let end = self.extent.1 - 1;
        let line = self.text[..end].rfind('\n').map_or(0, |line| line + 1);
        let mut out = self.text[self.extent.0..line].to_owned();
        let mut starts = Vec::new();
        for piece in pieces {
            out.push_str(&self.member_indent);
            starts.push(out.len());
            out.push_str(&piece.text);
            out.push('\n');
        }
        out.push_str(&self.text[line..self.extent.1]);
        Rewritten {
            range: self.extent,
            text: out,
            starts,
        }
    }

    /// A body on one line, or without braces, takes one line for each member.
    fn on_lines(&self, columns: &[usize], pieces: &[Piece]) -> Rewritten {
        let (open, close) = self.extent;
        let mut out = String::from(if self.braced { "{" } else { " {" });
        let mut starts = Vec::new();
        let line = |out: &mut String, text: &str| {
            out.push('\n');
            out.push_str(&self.member_indent);
            let start = out.len();
            out.push_str(text);
            start
        };
        let mut waiting = pieces.iter();
        let last = columns.last();
        for (member, (start, end)) in self.members.iter().enumerate() {
            if !columns.contains(&member) {
                line(&mut out, &self.text[*start..*end]);
                continue;
            }
            if let Some(piece) = waiting.next() {
                starts.push(line(&mut out, &piece.text));
            }
            if Some(&member) == last {
                for piece in waiting.by_ref() {
                    starts.push(line(&mut out, &piece.text));
                }
            }
        }
        for piece in waiting {
            starts.push(line(&mut out, &piece.text));
        }
        if self.braced {
            let written = self.members.last().map_or(open + 1, |(_, end)| *end);
            let rest = self.text[written..close - 1].trim();
            if !rest.is_empty() {
                line(&mut out, rest);
            }
        }
        out.push('\n');
        out.push_str(&self.indent);
        out.push('}');
        Rewritten {
            range: self.extent,
            text: out,
            starts,
        }
    }
}

/// The text of `extent` with each of `changes`, sorted ranges of the whole text, made in it.
fn replaced(text: &str, extent: (usize, usize), changes: Vec<((usize, usize), String)>) -> String {
    let mut out = String::new();
    let mut at = extent.0;
    for ((start, end), new) in changes {
        out.push_str(&text[at..start]);
        out.push_str(&new);
        at = end;
    }
    out.push_str(&text[at..extent.1]);
    out
}

/// The part of a replacement that differs from the text it replaces; `None` when nothing does.
fn smallest<'n>(
    text: &str,
    (start, end): (usize, usize),
    new: &'n str,
) -> Option<((usize, usize), &'n str)> {
    let old = &text[start..end];
    if old == new {
        return None;
    }
    let ahead = old
        .chars()
        .zip(new.chars())
        .take_while(|(old, new)| old == new)
        .map(|(character, _)| character.len_utf8())
        .sum::<usize>();
    let behind = old[ahead..]
        .chars()
        .rev()
        .zip(new[ahead..].chars().rev())
        .take_while(|(old, new)| old == new)
        .map(|(character, _)| character.len_utf8())
        .sum::<usize>();
    Some((
        (start + ahead, end - behind),
        &new[ahead..new.len() - behind],
    ))
}

fn starts_line(text: &str, offset: usize) -> bool {
    let line = text[..offset].rfind('\n').map_or(0, |line| line + 1);
    text[line..offset].trim().is_empty()
}

fn ends_line(text: &str, offset: usize) -> bool {
    text[offset..]
        .split('\n')
        .next()
        .is_some_and(|rest| rest.trim().is_empty())
}

/// The indentation of the line that holds `offset`.
fn indent_before(text: &str, offset: usize) -> &str {
    let line = text[..offset].rfind('\n').map_or(0, |line| line + 1);
    let content = &text[line..];
    &content[..content.len() - content.trim_start_matches([' ', '\t']).len()]
}

fn line_of(text: &str, offset: usize) -> u32 {
    text[..offset].matches('\n').count() as u32
}

fn lines_between(text: &str, start: usize, end: usize) -> u32 {
    text[start..end].matches('\n').count() as u32
}

fn position(text: &str, offset: usize) -> TextPosition {
    let line = text[..offset].rfind('\n').map_or(0, |line| line + 1);
    TextPosition::new(
        line_of(text, offset),
        crate::text::utf16_len(&text[line..offset]),
    )
}

fn byte_range(text: &str, range: TextRange) -> Option<(usize, usize)> {
    let offset = |position: TextPosition| {
        crate::text::position_to_byte_offset(text, position.line, position.character)
    };
    Some((offset(range.start)?, offset(range.end)?))
}
