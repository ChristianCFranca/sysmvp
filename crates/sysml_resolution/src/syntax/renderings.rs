//! Where a rendering is written: its braced body, the members in it and the comments that go with
//! each one. An editor that adds, moves or removes the columns of a table reads this instead of
//! looking for braces and comments in the text.

use sysml_v2_parser::ast::visit::*;
use sysml_v2_parser::ast::{
    Body, Node, RenderingUsage, RenderingUsageBodyElement, Span, ViewRenderingForm,
    ViewRenderingUsage,
};
use sysml_v2_parser::ParsedDocument;

use super::ParsedSource;
use crate::{TextPosition, TextRange};

/// A `rendering` usage, or the `render` member of a view, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxRendering {
    /// The whole declaration.
    pub range: TextRange,
    /// The rendering that `render X` names; absent for a declaration of its own.
    pub reference: Option<TextRange>,
    /// `{` to `}`, or the `;` of a declaration without a body.
    pub body: TextRange,
    /// Whether `body` is braced.
    pub braced: bool,
    /// The members of the body, in source order.
    pub members: Vec<SyntaxRenderingMember>,
}

/// One member of a rendering's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxRenderingMember {
    pub range: TextRange,
    /// The member with the comments written for it: those between the member before it and it,
    /// and one that follows it on its last line.
    pub with_comments: TextRange,
}

/// The rendering as byte offsets into the parsed source.
struct Found {
    range: Span,
    reference: Option<Span>,
    body: (usize, usize),
    braced: bool,
    members: Vec<Span>,
}

struct Finder<'d> {
    document: &'d ParsedDocument,
    start: usize,
    found: Option<Found>,
}

impl Finder<'_> {
    fn take(
        &mut self,
        range: &Span,
        reference: Option<Span>,
        body: &Body<RenderingUsageBodyElement>,
    ) {
        if range.offset != self.start || self.found.is_some() {
            return;
        }
        let (extent, braced) = match body {
            Body::Semicolon { semicolon_span } => (
                (
                    semicolon_span.offset,
                    semicolon_span.offset + semicolon_span.len,
                ),
                false,
            ),
            Body::Brace {
                open_span, close, ..
            } => {
                let close = close.span();
                ((open_span.offset, close.offset + close.len), true)
            }
        };
        self.found = Some(Found {
            range: *range,
            reference,
            body: extent,
            braced,
            members: body.members().map(|member| member.span).collect(),
        });
    }
}

impl Visitor for Finder<'_> {
    fn visit_rendering_usage(&mut self, node: &Node<RenderingUsage>) {
        self.take(&node.span, None, &node.body);
        walk_rendering_usage(self, node);
    }

    fn visit_view_rendering_usage(&mut self, node: &Node<ViewRenderingUsage>) {
        let reference = match node.form {
            ViewRenderingForm::Reference(reference) => self
                .document
                .qualified_reference(reference)
                .map(|view| view.metadata.span),
            ViewRenderingForm::Inline(_) => None,
        };
        self.take(&node.span, reference, &node.body);
        walk_view_rendering_usage(self, node);
    }
}

impl ParsedSource {
    /// The rendering whose whole declaration starts exactly at `start`.
    pub fn rendering_starting_at(&self, start: TextPosition) -> Option<SyntaxRendering> {
        let positions = self.positions();
        let mut finder = Finder {
            document: self.inner(),
            start: positions.offset(start)?,
            found: None,
        };
        finder.visit_root_namespace(self.inner());
        let found = finder.found?;
        let range = |start: usize, end: usize| {
            Some(TextRange::new(
                positions.position(start)?,
                positions.position(end)?,
            ))
        };
        let text = self.source();
        // Between two members there are only blanks, comments and the visibility of the second.
        let opened = found.body.0 + 1;
        let mut free = opened + trailing_comment(text.get(opened..found.body.1)?);
        let mut members = Vec::with_capacity(found.members.len());
        for member in &found.members {
            let end = member.offset + member.len;
            let first = free + first_written(text.get(free..member.offset)?);
            let last = end + trailing_comment(text.get(end..found.body.1)?);
            members.push(SyntaxRenderingMember {
                range: range(member.offset, end)?,
                with_comments: range(first, last)?,
            });
            free = last;
        }
        Some(SyntaxRendering {
            range: range(found.range.offset, found.range.offset + found.range.len)?,
            reference: match found.reference {
                Some(span) => Some(range(span.offset, span.offset + span.len)?),
                None => None,
            },
            body: range(found.body.0, found.body.1)?,
            braced: found.braced,
            members,
        })
    }
}

/// Where the first character that is not a blank is in `gap`, or its end.
fn first_written(gap: &str) -> usize {
    gap.len() - gap.trim_start().len()
}

/// The length of what `text` starts with when that is a comment alone up to the end of its line:
/// `;  // in kW` and `; /* in kW */`.
fn trailing_comment(text: &str) -> usize {
    let line = text.split('\n').next().unwrap_or_default().trim_end();
    let written = line.trim_start();
    let alone = written.starts_with("//")
        || written.starts_with("/*") && written.find("*/") == Some(written.len() - 2);
    if alone && !written.starts_with("//*") {
        line.len()
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::SyntaxAuthority;

    fn written<'t>(text: &'t str, range: TextRange, parsed: &ParsedSource) -> &'t str {
        let offset = |position| parsed.positions().offset(position).unwrap();
        &text[offset(range.start)..offset(range.end)]
    }

    #[test]
    fn a_member_keeps_the_comments_written_for_it() {
        let text = "package P {\n    rendering r :> asElementTable {\n        doc /* Mine. */\n        /* The rest. */\n        // Heaviest first.\n        // In kg.\n        view mass ordered :> columnView { expose Part::mass; } // kg\n        view 'é' ordered :> columnView;\n        // The end.\n    }\n}\n";
        let parsed = SyntaxAuthority::new().parse_text(text);
        assert!(parsed.is_clean());
        let rendering = parsed
            .rendering_starting_at(TextPosition::new(1, 4))
            .expect("the rendering");
        assert!(rendering.braced && rendering.reference.is_none());
        assert_eq!(
            rendering
                .members
                .iter()
                .map(|member| written(text, member.with_comments, &parsed))
                .collect::<Vec<_>>(),
            [
                "doc /* Mine. */",
                "/* The rest. */",
                "// Heaviest first.\n        // In kg.\n        view mass ordered :> columnView { expose Part::mass; } // kg",
                "view 'é' ordered :> columnView;",
            ]
        );
    }

    #[test]
    fn a_views_own_render_names_its_rendering() {
        let text = "package P { view v { render Views::asElementTable; } }";
        let parsed = SyntaxAuthority::new().parse_text(text);
        let rendering = parsed
            .rendering_starting_at(TextPosition::new(0, 21))
            .expect("the render member");
        assert!(!rendering.braced && rendering.members.is_empty());
        assert_eq!(
            written(text, rendering.reference.unwrap(), &parsed),
            "Views::asElementTable"
        );
        assert_eq!(written(text, rendering.body, &parsed), ";");
    }
}
