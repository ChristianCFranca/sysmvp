//! What an element without a name is called: what its author wrote, without the words its icon
//! already says.

use sysml_query::resolved_slice::ElementKind;

/// The characters of a comment or expression a row has room for.
const MAX_LABEL: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Statement {
    pub label: String,
    pub detail: Option<String>,
}

/// Reads the statement at the start of `source`.
pub(super) fn read(kind: ElementKind, source: &str) -> Statement {
    use ElementKind as K;
    let statement = |label: String, detail: Option<String>| Statement {
        label: if label.is_empty() {
            kind.as_str().to_owned()
        } else {
            shortened(label)
        },
        detail: detail.filter(|detail| !detail.is_empty()).map(shortened),
    };
    if matches!(
        kind,
        K::Documentation | K::Comment | K::TextualRepresentation
    ) {
        return statement(comment_body(source), None);
    }
    let (words, body) = words(source);
    let after = |keywords: &[&str]| {
        words
            .iter()
            .position(|word| keywords.contains(&word.text))
            .map(|index| &words[index + 1..])
    };
    let whole = || spelled(&words);
    // `#refinement dependency from a to b`: the icon says the kind, not the keyword.
    let marks = || {
        let end = words
            .iter()
            .position(|word| is_connector_keyword(word.text));
        Some(spelled(&words[..end.unwrap_or(0)])).filter(|marks| marks.starts_with('#'))
    };
    match kind {
        K::ConnectionUsage | K::InterfaceUsage | K::Connector | K::AllocationUsage => {
            match after(&["connect", "allocate"])
                .map(spelled)
                .or_else(|| ends_declared_in(body))
            {
                Some(ends) => statement(ends, marks()),
                None => statement(whole(), None),
            }
        }
        K::BindingConnectorAsUsage | K::BindingConnector => {
            statement(after(&["bind", "of"]).map_or_else(whole, spelled), marks())
        }
        K::Dependency => statement(
            after(&["from"])
                .or_else(|| after(&["dependency"]))
                .map_or_else(whole, spelled),
            marks(),
        ),
        K::TransitionUsage => statement(after(&["transition"]).map_or_else(whole, spelled), None),
        K::Import => statement(after(&["import"]).map_or_else(whole, spelled), None),
        K::FlowConnectionUsage | K::SuccessionFlowUsage => {
            let ends = after(&["from"])
                .or_else(|| after(&["flow", "message"]))
                .map_or_else(whole, spelled);
            let payload = after(&["of"]).map(|rest| {
                let end = rest.iter().position(|word| word.text == "from");
                spelled(&rest[..end.unwrap_or(rest.len())])
            });
            match payload {
                Some(payload) => {
                    let has_ends = after(&["from"]).is_some();
                    statement(payload, has_ends.then_some(ends))
                }
                None => statement(ends, None),
            }
        }
        K::SatisfyRequirementUsage => {
            let Some(start) = words.iter().position(|word| word.text == "satisfy") else {
                return statement(whole(), None);
            };
            let by = words.iter().position(|word| word.text == "by");
            let negated = start > 0 && words[start - 1].text == "not";
            let requirement = unqualified(&words[start + 1..by.unwrap_or(words.len())]);
            let not = if negated { "not " } else { "" };
            statement(
                format!("{not}satisfy {requirement}").trim_end().to_owned(),
                by.map(|by| format!("by {}", unqualified(&words[by + 1..]))),
            )
        }
        _ => statement(whole(), None),
    }
}

/// Whether the declaration at the start of `source` has the keyword `message`.
pub(super) fn is_message(source: &str) -> bool {
    words(source)
        .0
        .iter()
        .find(|word| matches!(word.text, "message" | "flow"))
        .is_some_and(|word| word.text == "message")
}

fn shortened(text: String) -> String {
    match text.char_indices().nth(MAX_LABEL) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text,
    }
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

/// A name, a symbol or a run of other characters, and whether blank space or a comment precedes it.
struct Word<'a> {
    text: &'a str,
    is_apart: bool,
}

fn spelled(words: &[Word<'_>]) -> String {
    let mut text = String::new();
    for word in words {
        if word.is_apart && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word.text);
    }
    text
}

/// The words without the namespaces before the last `::`.
fn unqualified(words: &[Word<'_>]) -> String {
    let start = words.iter().rposition(|word| word.text == "::");
    spelled(&words[start.map_or(0, |start| start + 1)..])
}

/// What the ends in the body of a connector reference, spelled as `connect` spells it:
/// `{ end #original ::> a; end #derive ::> b; }` is `a to b`. None when an end references nothing.
fn ends_declared_in(body: &str) -> Option<String> {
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
    match ends.as_slice() {
        [] | [_] => None,
        [source, target] => Some(format!("{source} to {target}")),
        _ => Some(format!("({})", ends.join(", "))),
    }
}

/// The feature after `::>` or `references`.
fn referenced(end: &[Word<'_>]) -> Option<String> {
    let start = end
        .iter()
        .position(|word| matches!(word.text, "::>" | "references"))?;
    let path = &end[start + 1..];
    let is_separator = |word: &Word<'_>| matches!(word.text, "." | "::");
    let length = path
        .windows(2)
        .position(|pair| !is_separator(&pair[0]) && !is_separator(&pair[1]))
        .map_or(path.len(), |last| last + 1);
    Some(spelled(&path[..length])).filter(|path| !path.is_empty())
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

/// The text between the marks of the first comment of `source`, on one line.
fn comment_body(source: &str) -> String {
    let Some(start) = source.find("/*") else {
        return String::new();
    };
    let body = &source[start + 2..];
    let body = body.find("*/").map_or(body, |end| &body[..end]);
    body.lines()
        .flat_map(|line| {
            let line = line.trim();
            line.strip_prefix('*').unwrap_or(line).split_whitespace()
        })
        .collect::<Vec<_>>()
        .join(" ")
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
            let expected = Statement {
                label: label.to_owned(),
                detail,
            };
            assert_eq!(read(kind, source), expected, "{source}");
        }
    }

    #[test]
    fn a_message_is_a_flow_declared_with_its_keyword() {
        for (source, expected) in [
            ("message of m : M from a to b;", true),
            ("ref #mark message warn;", true),
            ("flow message from a to b;", false),
            ("flow of M from a to b;", false),
        ] {
            assert_eq!(is_message(source), expected, "{source}");
        }
    }

    #[test]
    fn a_long_statement_is_cut_between_characters() {
        let Statement { label, .. } =
            read(ElementKind::Comment, &format!("/* {} */", "é".repeat(300)));
        assert_eq!(label.chars().count(), MAX_LABEL + 1);
    }
}
