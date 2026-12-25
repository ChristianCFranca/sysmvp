//! `Import`, `AliasMember` and `DefinitionMember`, which every definition and usage body owns.
//!
//! `DefinitionBodyItem` (SysML 8.2.2.6.1), `InterfaceBodyItem` (8.2.2.14.1), `NonBehaviorBodyItem`
//! (8.2.2.17.1, reached by action, state, calculation and case bodies) and `MetadataBody`
//! (8.2.2.27) each list the same three alternatives. Only `EnumerationBody` leaves them out.
//!
//! `metadata def` is the one `DefinitionElement` not read here; the bodies that own it have a
//! variant for it.

use crate::ast::{NamespaceMember, Node};
use crate::parser::lex::{starts_with_keyword, visibility_prefix, ws_and_notes};
use crate::parser::{node_from_to, Input};
use nom::IResult;

/// Members named by one keyword.
const NAMESPACE_KEYWORDS: &[&[u8]] = &[
    b"import",
    b"alias",
    b"package",
    b"library",
    b"standard",
    b"dependency",
];

/// The kind keyword of each `DefinitionElement` spelled `<kind> def`.
const DEFINITION_KINDS: &[&[u8]] = &[
    b"attribute",
    b"enum",
    b"occurrence",
    b"individual",
    b"item",
    b"part",
    b"connection",
    b"flow",
    b"interface",
    b"allocation",
    b"port",
    b"action",
    b"calc",
    b"state",
    b"constraint",
    b"requirement",
    b"concern",
    b"case",
    b"analysis",
    b"verification",
    b"use",
    b"view",
    b"viewpoint",
    b"rendering",
];

/// Parse the member as the package-level production of the same name and wrap it with `variant`.
///
/// `owned` lists the keywords the calling body keeps a variant of its own for; those members are
/// left to it. The choice is made on the leading keywords alone, so no member is parsed twice.
pub(crate) fn namespace_member<'a, T>(
    input: Input<'a>,
    owned: &[&[u8]],
    variant: impl FnOnce(NamespaceMember) -> T,
) -> IResult<Input<'a>, Node<T>> {
    let refuse = || nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Tag));
    let start = input;
    let (at, _) = ws_and_notes(input)?;
    match leading_keyword(at) {
        Some(keyword) if !owned.contains(&keyword) => {}
        _ => return Err(refuse()),
    }
    crate::parser::span::reference_transaction(at, |at| {
        let (rest, member) = crate::parser::package::package_body_element(at)?;
        let member = NamespaceMember::from_package_member(member).ok_or_else(refuse)?;
        Ok((rest, node_from_to(start, rest, variant(member))))
    })
}

/// The keyword that says which namespace member starts here, past `MemberPrefix` and
/// `OccurrenceDefinitionPrefix`; `None` when the member is something else, a usage included.
///
/// A member that opens with its `#` extension is `None` too: every body already reads that
/// spelling, as an `ExtendedDefinition` or as a prefix of the member after it.
fn leading_keyword(input: Input<'_>) -> Option<&'static [u8]> {
    let (input, _) = visibility_prefix(input).ok()?;
    let (mut input, _) = ws_and_notes(input).ok()?;
    if let Some(keyword) = keyword_of(input, NAMESPACE_KEYWORDS) {
        return Some(keyword);
    }
    if let Some(prefix) = keyword_of(input, &[b"abstract", b"variation"]) {
        input = after(input, prefix)?;
    }
    if starts_with_keyword(input.fragment(), b"individual") {
        input = after(input, b"individual")?;
        if starts_with_keyword(input.fragment(), b"def") {
            return Some(b"individual");
        }
    }
    let kind = keyword_of(input, DEFINITION_KINDS)?;
    let mut input = after(input, kind)?;
    if kind == b"use" {
        input = after(input, b"case")?;
    }
    starts_with_keyword(input.fragment(), b"def").then_some(kind)
}

fn keyword_of(input: Input<'_>, keywords: &[&'static [u8]]) -> Option<&'static [u8]> {
    keywords
        .iter()
        .copied()
        .find(|keyword| starts_with_keyword(input.fragment(), keyword))
}

/// The input after `keyword` and the trivia that follows it, when `keyword` is there.
fn after<'a>(input: Input<'a>, keyword: &[u8]) -> Option<Input<'a>> {
    if !starts_with_keyword(input.fragment(), keyword) {
        return None;
    }
    let (rest, ()) = ws_and_notes(crate::parser::advance(input, keyword.len())).ok()?;
    Some(rest)
}
