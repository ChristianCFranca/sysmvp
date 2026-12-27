use crate::ast::{AllocationDef, AllocationUsage, Membership, Node};
use crate::parser::body::semicolon_or_structured_definition_body;
use crate::parser::definition_prefix::{parse_definition_prefix, DefinitionPrefixOptions};
use crate::parser::lex::{visibility_prefix, ws1, ws_and_notes};
use crate::parser::node_from_to;
use crate::parser::usage::feature_usage_header;
use crate::parser::Input;
use nom::bytes::complete::tag;
use nom::combinator::opt;
use nom::sequence::preceded;
use nom::IResult;
use nom::Parser;

/// Allocate end: optional `endName ::>` then an expression (`logical ::> torqueGenerator`).
fn allocation_end_expr(
    input: Input<'_>,
) -> IResult<Input<'_>, Node<crate::ast::KermlConnectorEnd>> {
    crate::parser::constraint::kerml_connector_end(input)
}

/// The ends of an `allocate` clause: the two of a `BinaryConnectorPart`, or all those of a
/// `NaryConnectorPart`.
#[derive(Default)]
struct AllocationEnds {
    source: Option<Node<crate::ast::KermlConnectorEnd>>,
    target: Option<Node<crate::ast::KermlConnectorEnd>>,
    nary_ends: Vec<Node<crate::ast::KermlConnectorEnd>>,
}

/// `'allocate' ConnectorPart`, with `ConnectorPart = BinaryConnectorPart | NaryConnectorPart`
/// (SysML 8.2.2.13.1, 8.2.2.15): `allocate logical ::> torqueGenerator to physical ::> powerTrain`
/// or `allocate ( logical ::> torqueGenerator, physical ::> powerTrain )`. Both alternatives of
/// `AllocationUsageDeclaration` read it, so the anonymous usage takes the same ends the named one
/// does.
fn allocate_connector_part(input: Input<'_>) -> IResult<Input<'_>, AllocationEnds> {
    let (input, _) = preceded(ws_and_notes, tag(&b"allocate"[..])).parse(input)?;
    let (open, _) = ws_and_notes(input)?;
    if open.fragment().starts_with(b"(") {
        let (input, _) = tag(&b"("[..]).parse(open)?;
        let (input, first) = preceded(ws_and_notes, allocation_end_expr).parse(input)?;
        let (input, more) = nom::multi::many1(preceded(
            preceded(ws_and_notes, tag(&b","[..])),
            preceded(ws_and_notes, allocation_end_expr),
        ))
        .parse(input)?;
        let (input, _) = preceded(ws_and_notes, tag(&b")"[..])).parse(input)?;
        let mut nary_ends = vec![first];
        nary_ends.extend(more);
        return Ok((
            input,
            AllocationEnds {
                nary_ends,
                ..AllocationEnds::default()
            },
        ));
    }
    let (input, source) = preceded(ws1, allocation_end_expr).parse(input)?;
    let (input, _) = preceded(ws_and_notes, tag(&b"to"[..])).parse(input)?;
    let (input, target) = preceded(ws1, allocation_end_expr).parse(input)?;
    Ok((
        input,
        AllocationEnds {
            source: Some(source),
            target: Some(target),
            nary_ends: Vec::new(),
        },
    ))
}

pub(crate) fn allocation_def(input: Input<'_>) -> IResult<Input<'_>, Node<AllocationDef>> {
    let start = input;
    let (input, prefix) = parse_definition_prefix(
        input,
        DefinitionPrefixOptions::new(b"allocation")
            .def_required()
            .individual_allowed()
            .with_captured_visibility(),
    )?;
    let (input, body) = semicolon_or_structured_definition_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AllocationDef {
                definition_prefix: prefix.basic_prefix,
                is_individual: prefix.is_individual,
                identification: prefix.identification,
                specializes: prefix.specializes,
                body,
                membership: Membership::owning(prefix.visibility, prefix.visibility_span),
            },
        ),
    ))
}

pub(crate) fn allocation_usage(input: Input<'_>) -> IResult<Input<'_>, Node<AllocationUsage>> {
    let start = input;
    let (input, (visibility_span, visibility)) = visibility_prefix(input)?;
    let (input, _) = ws_and_notes(input)?;
    let (input, _) = nom::combinator::opt(preceded(tag(&b"abstract"[..]), ws1)).parse(input)?;
    let (input, _) = tag(&b"allocation"[..]).parse(input)?;
    let (input, _) = ws1(input)?;
    // `allocation allocate a to b;`: the keyword opens the ends, it does not name the usage.
    let (input, short_name) = crate::parser::lex::short_name_prefix(input)?;
    let (peek, _) = ws_and_notes(input)?;
    let (input, name_str) = if crate::parser::lex::starts_with_keyword(peek.fragment(), b"allocate")
    {
        (input, None)
    } else {
        let (input, identification) = crate::parser::lex::identification(input)?;
        (input, identification.name)
    };

    let (input, header) = feature_usage_header(input)?;
    let typing = header.typing;
    let (input, ends) = opt(allocate_connector_part).parse(input)?;
    let AllocationEnds {
        source,
        target,
        nary_ends,
    } = ends.unwrap_or_default();
    let (input, _) = ws_and_notes(input)?;
    let (input, body) = semicolon_or_structured_definition_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AllocationUsage {
                name: name_str,
                short_name,
                typing,
                subsets: header.subsets,
                redefines: header.redefines,
                references: header.references,
                source,
                target,
                nary_ends,
                body,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

pub(crate) fn allocate_usage(input: Input<'_>) -> IResult<Input<'_>, Node<AllocationUsage>> {
    let start = input;
    let (input, (visibility_span, visibility)) = visibility_prefix(input)?;
    let (input, ends) = allocate_connector_part(input)?;
    let (input, body) = semicolon_or_structured_definition_body(input)?;
    Ok((
        input,
        node_from_to(
            start,
            input,
            AllocationUsage {
                // The `'allocate' ConnectorPart` alternative is anonymous; there is no `Identification` to carry one.
                short_name: None,
                name: None,
                typing: None,
                subsets: None,
                redefines: None,
                references: Vec::new(),
                source: ends.source,
                target: ends.target,
                nary_ends: ends.nary_ends,
                body,
                membership: Membership::feature(visibility, visibility_span),
            },
        ),
    ))
}

#[cfg(test)]
mod membership_tests {
    use super::*;

    fn input(text: &str) -> Input<'_> {
        crate::parser::span::test_input(text)
    }

    // --- parser work item 4b (final sweep): Membership on AllocationDef/AllocationUsage ---

    #[test]
    fn allocation_def_parses_end_members() {
        let (rest, node) = allocation_def(input(
            "allocation def LogicalToPhysical {\n\tend logical : LogicalElement;\n\tend physical : PhysicalElement;\n}",
        ))
        .expect("allocation def with ends");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        let crate::ast::DefinitionBody::Brace { elements, .. } = &node.value.body else {
            panic!("expected brace body");
        };
        assert_eq!(elements.len(), 2);
        for el in elements {
            let crate::ast::DefinitionBodyElement::OccurrenceMember(m) = &el.value else {
                panic!("expected OccurrenceMember, got {:?}", el.value);
            };
            assert!(
                matches!(m.value, crate::ast::OccurrenceBodyElement::EndDecl(_)),
                "expected EndDecl, got {:?}",
                m.value
            );
        }
    }

    #[test]
    fn allocation_def_visibility_prefix_is_captured_on_membership() {
        let (rest, node) =
            allocation_def(input("private allocation def A1;")).expect("allocation def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Private)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::OwningMembership
        );
    }

    #[test]
    fn allocation_def_without_visibility_prefix_has_no_membership_visibility() {
        let (rest, node) = allocation_def(input("allocation def A1;")).expect("allocation def");
        assert!(rest.fragment().is_empty(), "rest: {:?}", rest.fragment());
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn allocation_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) =
            allocation_usage(input("protected allocation a1;")).expect("allocation usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Protected)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn allocation_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) = allocation_usage(input("allocation a1;")).expect("allocation usage");
        assert_eq!(node.value.membership.visibility, None);
    }

    #[test]
    fn allocate_usage_visibility_prefix_is_captured_on_membership() {
        let (_, node) = allocate_usage(input("public allocate a to b;")).expect("allocate usage");
        assert_eq!(
            node.value.membership.visibility,
            Some(crate::ast::Visibility::Public)
        );
        assert_eq!(
            node.value.membership.kind,
            crate::ast::MembershipKind::FeatureMembership
        );
    }

    #[test]
    fn allocate_usage_without_visibility_prefix_has_no_membership_visibility() {
        let (_, node) = allocate_usage(input("allocate a to b;")).expect("allocate usage");
        assert_eq!(node.value.membership.visibility, None);
    }
}
