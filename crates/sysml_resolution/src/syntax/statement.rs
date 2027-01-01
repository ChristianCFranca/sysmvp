//! What an element without a name is called: what its author wrote, without the words its kind
//! already says.
//!
//! Like the cursor queries, these are lexical answers about SysML text. They borrow the words of
//! the source and copy none.

use std::fmt;

use sysml_contract::ElementKind;

/// How a declaration reads to someone who already knows its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxStatement<'a> {
    /// What the author wrote, without the words its kind says: `a.b to c` for a `connect`.
    pub label: SyntaxPhrase<'a>,
    /// What comes second: the ends of a flow with a payload, the element that satisfies, the
    /// marks before a connector (`#refinement`).
    pub detail: Option<SyntaxPhrase<'a>>,
    /// Whether the author declared a flow with the keyword `message`.
    pub is_message: bool,
}

/// Words of a source. It displays as one line, with a space where the source has blank space or a
/// comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxPhrase<'a> {
    words: Vec<Word<'a>>,
}

impl fmt::Display for SyntaxPhrase<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, word) in self.words.iter().enumerate() {
            if word.is_apart && index > 0 {
                formatter.write_str(" ")?;
            }
            formatter.write_str(word.text)?;
        }
        Ok(())
    }
}

/// A name, a symbol or another character, and whether blank space or a comment precedes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Word<'a> {
    text: &'a str,
    is_apart: bool,
}

/// A word after a space.
const fn apart(text: &str) -> Word<'_> {
    Word {
        text,
        is_apart: true,
    }
}

/// A word that follows the one before it.
const fn joined(text: &str) -> Word<'_> {
    Word {
        text,
        is_apart: false,
    }
}

/// Reads the declaration of an element of `kind` that starts where `source` does.
pub fn statement_at(kind: ElementKind, source: &str) -> SyntaxStatement<'_> {
    use ElementKind as K;
    let (words, body) = words(source);
    let after = |keywords: &[&str]| {
        words
            .iter()
            .position(|word| keywords.contains(&word.text))
            .map(|index| words[index + 1..].to_vec())
    };
    let whole = || words.clone();
    // `#refinement dependency from a to b`: the kind is not said twice.
    let marks = || {
        let end = words
            .iter()
            .position(|word| is_connector_keyword(word.text));
        Some(words[..end.unwrap_or(0)].to_vec())
            .filter(|marks| marks.first().is_some_and(|word| word.text == "#"))
    };
    let (label, detail) = match kind {
        K::Documentation | K::Comment | K::TextualRepresentation => (comment_body(source), None),
        K::ConnectionUsage | K::InterfaceUsage | K::Connector | K::AllocationUsage => {
            match after(&["connect", "allocate"]).or_else(|| ends_declared_in(body)) {
                Some(ends) => (ends, marks()),
                None => (whole(), None),
            }
        }
        K::BindingConnectorAsUsage | K::BindingConnector => {
            (after(&["bind", "of"]).unwrap_or_else(whole), marks())
        }
        K::Dependency => (
            after(&["from"])
                .or_else(|| after(&["dependency"]))
                .unwrap_or_else(whole),
            marks(),
        ),
        K::TransitionUsage => (after(&["transition"]).unwrap_or_else(whole), None),
        K::Import => (after(&["import"]).unwrap_or_else(whole), None),
        K::FlowConnectionUsage | K::SuccessionFlowUsage => {
            let ends = after(&["from"]);
            let payload = after(&["of"]).map(|mut payload| {
                let end = payload.iter().position(|word| word.text == "from");
                payload.truncate(end.unwrap_or(payload.len()));
                payload
            });
            match payload {
                Some(payload) => (payload, ends),
                None => (
                    ends.or_else(|| after(&["flow", "message"]))
                        .unwrap_or_else(whole),
                    None,
                ),
            }
        }
        K::SatisfyRequirementUsage => satisfaction(&words).unwrap_or_else(|| (whole(), None)),
        _ => (whole(), None),
    };
    SyntaxStatement {
        label: SyntaxPhrase {
            words: if label.is_empty() {
                vec![apart(kind.as_str())]
            } else {
                label
            },
        },
        detail: detail
            .filter(|words| !words.is_empty())
            .map(|words| SyntaxPhrase { words }),
        is_message: kind == K::FlowConnectionUsage && is_message(&words),
    }
}

/// `assert not satisfy P::r by Q::e` is `not satisfy r`, `by e`.
fn satisfaction<'a>(words: &[Word<'a>]) -> Option<(Vec<Word<'a>>, Option<Vec<Word<'a>>>)> {
    let start = words.iter().position(|word| word.text == "satisfy")?;
    let by = words.iter().position(|word| word.text == "by");
    let is_negated = start > 0 && words[start - 1].text == "not";
    let first = if is_negated { start - 1 } else { start };
    let mut label = words[first..=start].to_vec();
    label.extend(unqualified(&words[start + 1..by.unwrap_or(words.len())]));
    let satisfier = by.map(|by| {
        let mut satisfier = vec![words[by]];
        satisfier.extend(unqualified(&words[by + 1..]));
        satisfier
    });
    Some((label, satisfier))
}

/// Whether a flow is declared with the keyword `message`.
fn is_message(words: &[Word<'_>]) -> bool {
    words
        .iter()
        .find(|word| matches!(word.text, "message" | "flow"))
        .is_some_and(|word| word.text == "message")
}

/// Whether a word starts the declaration that marks such as `#refinement` stand before.
fn is_connector_keyword(word: &str) -> bool {
    matches!(
        word,
        "dependency"
            | "connection"
            | "connect"
            | "connector"
            | "interface"
            | "allocation"
            | "allocate"
            | "binding"
            | "bind"
    )
}

/// The words without the namespaces before the last `::`, after a space.
fn unqualified<'a>(words: &[Word<'a>]) -> Vec<Word<'a>> {
    let start = words.iter().rposition(|word| word.text == "::");
    let mut name = words[start.map_or(0, |start| start + 1)..].to_vec();
    if let Some(first) = name.first_mut() {
        first.is_apart = true;
    }
    name
}

/// What the ends in the body of a connector reference, spelled as `connect` spells it:
/// `{ end #original ::> a; end #derive ::> b; }` is `a to b`. None when an end references nothing.
fn ends_declared_in(body: &str) -> Option<Vec<Word<'_>>> {
    let mut rest = body.strip_prefix('{')?;
    let mut depth = 1;
    let mut ends = Vec::new();
    while depth > 0 {
        let (statement, terminator) = words(rest);
        if depth == 1 {
            if let Some(end) = statement.iter().position(|word| word.text == "end") {
                ends.push(referenced(&statement[end + 1..])?);
            }
        }
        match terminator.chars().next()? {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        rest = &terminator[1..];
    }
    let is_binary = match ends.len() {
        0 | 1 => return None,
        count => count == 2,
    };
    let mut list = Vec::new();
    for (index, end) in ends.into_iter().enumerate() {
        match (is_binary, index) {
            (_, 0) => {}
            (true, _) => list.push(apart("to")),
            (false, _) => list.push(joined(",")),
        }
        list.extend(end);
    }
    if !is_binary {
        list[0].is_apart = false;
        list.insert(0, apart("("));
        list.push(joined(")"));
    }
    Some(list)
}

/// The feature after `::>` or `references`, after a space.
fn referenced<'a>(end: &[Word<'a>]) -> Option<Vec<Word<'a>>> {
    let start = end
        .iter()
        .position(|word| matches!(word.text, "::>" | "references"))?;
    let path = &end[start + 1..];
    let is_separator = |word: &Word<'_>| matches!(word.text, "." | "::");
    let length = path
        .windows(2)
        .position(|pair| !is_separator(&pair[0]) && !is_separator(&pair[1]))
        .map_or(path.len(), |last| last + 1);
    let mut path = path[..length].to_vec();
    path.first_mut()?.is_apart = true;
    Some(path)
}

/// The words of a statement up to its `;` or its body, and the source from there.
fn words(source: &str) -> (Vec<Word<'_>>, &str) {
    let mut words = Vec::new();
    let mut rest = source;
    let mut is_apart = false;
    while let Some(first) = rest.chars().next() {
        let length = if first.is_whitespace() {
            is_apart = true;
            rest = rest.trim_start();
            continue;
        } else if rest.starts_with("//*") || rest.starts_with("/*") {
            is_apart = true;
            rest = rest.find("*/").map_or("", |end| &rest[end + 2..]);
            continue;
        } else if rest.starts_with("//") {
            is_apart = true;
            rest = rest.find('\n').map_or("", |end| &rest[end..]);
            continue;
        } else if matches!(first, ';' | '{' | '}') {
            break;
        } else if first == '\'' || first == '"' {
            quoted_length(rest, first)
        } else if is_name(first) {
            rest.find(|character| !is_name(character))
                .unwrap_or(rest.len())
        } else if rest.starts_with("::>") {
            3
        } else if rest.starts_with("::") {
            2
        } else {
            first.len_utf8()
        };
        words.push(Word {
            text: &rest[..length],
            is_apart,
        });
        is_apart = false;
        rest = &rest[length..];
    }
    (words, rest)
}

fn is_name(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

fn quoted_length(text: &str, quote: char) -> usize {
    let mut is_escaped = false;
    for (index, character) in text.char_indices().skip(1) {
        if is_escaped {
            is_escaped = false;
        } else if character == '\\' {
            is_escaped = true;
        } else if character == quote {
            return index + quote.len_utf8();
        }
    }
    text.len()
}

/// The words between the marks of the first comment of `source`.
fn comment_body(source: &str) -> Vec<Word<'_>> {
    let Some(start) = source.find("/*") else {
        return Vec::new();
    };
    let body = &source[start + 2..];
    let body = body.find("*/").map_or(body, |end| &body[..end]);
    body.lines()
        .flat_map(|line| {
            let line = line.trim();
            line.strip_prefix('*').unwrap_or(line).split_whitespace()
        })
        .map(apart)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statement_says_what_its_icon_does_not() {
        use ElementKind as K;
        for (kind, source, label, detail) in [
            (
                K::ConnectionUsage,
                "connect a.b to c { doc /* x */ }",
                "a.b to c",
                "",
            ),
            (
                K::ConnectionUsage,
                "connection : Wire connect (a, b, c);",
                "(a, b, c)",
                "",
            ),
            (
                K::ConnectionUsage,
                "connection : Wire;",
                "connection : Wire",
                "",
            ),
            (
                K::ConnectionUsage,
                "#derivation connection { doc /* ; */ end #original ::> need; \
                 end #derive ::> P::'a b'.c { doc /* } */ } attribute x = 1; } end e ::> f;",
                "need to P::'a b'.c",
                "#derivation",
            ),
            (
                K::ConnectionUsage,
                "#conflict connection { end a references x; end ::> y; end ::> z :> w; }",
                "(x, y, z)",
                "#conflict",
            ),
            (
                K::AllocationUsage,
                "allocation { end ::> a; end ::> b; }",
                "a to b",
                "",
            ),
            (
                K::ConnectionUsage,
                "#conflict connection { end part a; end part b; }",
                "#conflict connection",
                "",
            ),
            (
                K::InterfaceUsage,
                "interface : 'to connect' connect\n  p to // note\n  q;",
                "p to q",
                "",
            ),
            (K::AllocationUsage, "allocate a to b;", "a to b", ""),
            (K::Dependency, "dependency from a to b, c;", "a to b, c", ""),
            (
                K::Dependency,
                "#refinement dependency a to b;",
                "a to b",
                "#refinement",
            ),
            (
                K::ConnectionUsage,
                "#P::conflict connection connect a to b;",
                "a to b",
                "#P::conflict",
            ),
            (
                K::BindingConnectorAsUsage,
                "bind a.x = b.x;",
                "a.x = b.x",
                "",
            ),
            (K::BindingConnector, "binding of a = b;", "a = b", ""),
            (
                K::FlowConnectionUsage,
                "flow of Steam from a.out to b.in;",
                "Steam",
                "a.out to b.in",
            ),
            (
                K::FlowConnectionUsage,
                "flow a.out to b.in;",
                "a.out to b.in",
                "",
            ),
            (
                K::FlowConnectionUsage,
                "flow from a.out to b.in;",
                "a.out to b.in",
                "",
            ),
            (K::FlowConnectionUsage, "message of m : M;", "m : M", ""),
            (
                K::SuccessionFlowUsage,
                "succession flow of X from a to b;",
                "X",
                "a to b",
            ),
            (
                K::SatisfyRequirementUsage,
                "satisfy R::'by; hand' by P::kettle.jug;",
                "satisfy 'by; hand'",
                "by kettle.jug",
            ),
            (
                K::SatisfyRequirementUsage,
                "assert not satisfy r by p;",
                "not satisfy r",
                "by p",
            ),
            (K::SatisfyRequirementUsage, "satisfy r;", "satisfy r", ""),
            (K::Import, "private import SI::*;", "SI::*", ""),
            (
                K::SuccessionAsUsage,
                "first a then b;",
                "first a then b",
                "",
            ),
            (
                K::TransitionUsage,
                "transition first a accept s then b;",
                "first a accept s then b",
                "",
            ),
            (
                K::Documentation,
                "doc /* The driver\n  * steers. */ part x;",
                "The driver steers.",
                "",
            ),
            (K::ActionUsage, ";", "ActionUsage", ""),
            (K::ConnectionUsage, "connect 'open", "'open", ""),
        ] {
            let detail = Some(detail.to_owned()).filter(|detail| !detail.is_empty());
            let read = statement_at(kind, source);
            assert_eq!(read.label.to_string(), label, "{source}");
            assert_eq!(
                read.detail.map(|detail| detail.to_string()),
                detail,
                "{source}"
            );
        }
    }

    #[test]
    fn a_message_is_a_flow_declared_with_its_keyword() {
        for (kind, source, expected) in [
            (
                ElementKind::FlowConnectionUsage,
                "message of m : M from a to b;",
                true,
            ),
            (
                ElementKind::FlowConnectionUsage,
                "ref #mark message warn;",
                true,
            ),
            (
                ElementKind::FlowConnectionUsage,
                "flow message from a to b;",
                false,
            ),
            (
                ElementKind::FlowConnectionUsage,
                "flow of M from a to b;",
                false,
            ),
            (ElementKind::PartUsage, "part message;", false),
        ] {
            assert_eq!(statement_at(kind, source).is_message, expected, "{source}");
        }
    }
}
