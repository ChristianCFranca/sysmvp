//! `Import`, `AliasMember`, `DefinitionMember` and the usage members, which every definition and
//! usage body owns. An `AnnotatingElement` is a `DefinitionMember` too: each body reads the bare
//! ones itself, and the ones behind a visibility (`private doc /* ... */`) come from here.
//!
//! `DefinitionBodyItem` (SysML 8.2.2.6.1), `InterfaceBodyItem` (8.2.2.14.1), `NonBehaviorBodyItem`
//! (8.2.2.17.1, reached by action, state, calculation and case bodies) and `MetadataBody`
//! (8.2.2.27) each list the first three alternatives. Only `EnumerationBody` leaves them out.
//!
//! The same productions list `NonOccurrenceUsageElement`, `StructureUsageElement` and
//! `BehaviorUsageElement` (8.2.2.6.4), the usages a package owns too. A body tries its own
//! variants first; [`or_usage_member`] reads the usages it has none for, and the occurrence usages
//! a `SourceSuccessionMember` (`then`) introduces.

use crate::ast::{NamespaceMember, Node, PackageBodyElement, SourceSuccession};
use crate::parser::lex::{starts_with_keyword, visibility_prefix, ws_and_notes};
use crate::parser::{node_from_to, Input};
use nom::{IResult, Parser};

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
    b"metadata",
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
    let start = input;
    let (at, _) = ws_and_notes(input)?;
    if let Ok((rest, annotating)) = crate::parser::body::visible_annotating_member(at) {
        let member = Node::new(
            annotating.span,
            PackageBodyElement::Annotating(annotating.value),
        );
        let member =
            NamespaceMember::from_package_member(Box::new(member)).ok_or_else(|| refusal(at))?;
        return Ok((rest, node_from_to(start, rest, variant(member))));
    }
    match leading_keyword(at) {
        Some(keyword) if !owned.contains(&keyword) => {}
        _ => return Err(refusal(input)),
    }
    crate::parser::span::reference_transaction(at, |at| {
        let (rest, member) = crate::parser::package::package_body_element(at)?;
        let member = NamespaceMember::from_package_member(member).ok_or_else(|| refusal(at))?;
        Ok((rest, node_from_to(start, rest, variant(member))))
    })
}

/// Parse a member with the body's `own` parser and, when that refuses it, as the usage a package
/// would own, wrapped with `variant`.
///
/// `own` keeps first refusal, so a member it reads keeps the node it always had. Its error is the
/// one reported when the member is no usage either.
pub(crate) fn or_usage_member<'a, T>(
    input: Input<'a>,
    own: impl FnOnce(Input<'a>) -> IResult<Input<'a>, Node<T>>,
    variant: impl FnOnce(NamespaceMember) -> T,
) -> IResult<Input<'a>, Node<T>> {
    or_member(input, own, usage_member, variant)
}

/// [`or_usage_member`] for an interface body, whose `InterfaceNonOccurrenceUsageElement`
/// (SysML 8.2.2.14.1) leaves `DefaultReferenceUsage` out.
pub(crate) fn or_interface_usage_member<'a, T>(
    input: Input<'a>,
    own: impl FnOnce(Input<'a>) -> IResult<Input<'a>, Node<T>>,
    variant: impl FnOnce(NamespaceMember) -> T,
) -> IResult<Input<'a>, Node<T>> {
    let keyword_led = |input: Input<'a>| {
        let (rest, member) = usage_member(input)?;
        if matches!(
            member.member().value,
            PackageBodyElement::DefaultReferenceUsage(_)
        ) {
            return Err(refusal(input));
        }
        Ok((rest, member))
    };
    or_member(input, own, keyword_led, variant)
}

fn or_member<'a, T>(
    input: Input<'a>,
    own: impl FnOnce(Input<'a>) -> IResult<Input<'a>, Node<T>>,
    usage: impl FnOnce(Input<'a>) -> IResult<Input<'a>, NamespaceMember>,
    variant: impl FnOnce(NamespaceMember) -> T,
) -> IResult<Input<'a>, Node<T>> {
    match own(input) {
        Err(nom::Err::Error(refused)) => match usage(input) {
            Ok((rest, member)) => Ok((rest, node_from_to(input, rest, variant(member)))),
            Err(_) => Err(nom::Err::Error(refused)),
        },
        parsed => parsed,
    }
}

/// A usage read as the package-level production of the same name. A KerML body has no SysML usage
/// members, so it refuses every one.
///
/// A keyword-less usage is read only with a typing or specialization clause. Without one
/// (`misspelt;`, `x = y;`) it is far more often a mistake, and the body's recovery names it.
pub(crate) fn usage_member(input: Input<'_>) -> IResult<Input<'_>, NamespaceMember> {
    if input.extra.name_language() == crate::ast::NameLanguage::Kerml {
        return Err(refusal(input));
    }
    if let Ok((rest, then_span)) = crate::parser::occurrence_prefix::keyword_token(input, b"then") {
        return successor_member(rest, then_span);
    }
    crate::parser::span::reference_transaction(input, |input| {
        let (rest, member) = crate::parser::package::package_body_element(input)?;
        if let PackageBodyElement::DefaultReferenceUsage(usage) = &member.value {
            let usage = &usage.value;
            if usage.typing.is_none() && usage.subsets.is_none() && usage.redefines.is_none() {
                return Err(refusal(input));
            }
        }
        let member = NamespaceMember::from_package_member(member).ok_or_else(|| refusal(input))?;
        Ok((rest, member))
    })
}

/// The rest of `( SourceSuccessionMember )? OccurrenceUsageMember` (SysML 8.2.2.6.1) after its
/// `then`: the source end's multiplicity and the occurrence usage.
fn successor_member(
    input: Input<'_>,
    then_span: crate::ast::Span,
) -> IResult<Input<'_>, NamespaceMember> {
    crate::parser::span::reference_transaction(input, |input| {
        let (at, multiplicity) =
            nom::combinator::opt(crate::parser::usage::multiplicity_node).parse(input)?;
        refuse_then(at)?;
        let (rest, member) = crate::parser::package::package_body_element(at)?;
        let succession = SourceSuccession {
            then_span,
            multiplicity,
        };
        let member =
            NamespaceMember::from_successor(succession, member).ok_or_else(|| refusal(input))?;
        Ok((rest, member))
    })
}

/// Refuses a `then` where the grammar has none. The usages that keep a `then` of their own would
/// read the second one of `then then part p;`, and the one of `return then part p;`.
pub(crate) fn refuse_then(
    input: Input<'_>,
) -> Result<(), nom::Err<nom::error::Error<Input<'_>>>> {
    match crate::parser::occurrence_prefix::keyword_token(input, b"then") {
        Ok(_) => Err(refusal(input)),
        Err(_) => Ok(()),
    }
}

fn refusal(input: Input<'_>) -> nom::Err<nom::error::Error<Input<'_>>> {
    nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Tag))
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
