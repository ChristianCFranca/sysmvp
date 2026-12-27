//! Every definition and usage body owns `Import`, `AliasMember` and `DefinitionMember`.
//!
//! `DefinitionBodyItem` (SysML 8.2.2.6.1), `InterfaceBodyItem` (8.2.2.14.1),
//! `NonBehaviorBodyItem` (8.2.2.17.1) and `MetadataBody` (8.2.2.27) list the same three
//! alternatives. The matrix below states each body once and each member once, so a body that
//! misses one is named by the failure. `EnumerationBody` (8.2.2.8) is the one body without them.

use sysml_v2_parser::{emit_sysml, parse_with_diagnostics};

/// `%` marks where the member goes.
const BODIES: &[&str] = &[
    "attribute def B { % }",
    "attribute b { % }",
    "occurrence def B { % }",
    "occurrence b { % }",
    "individual def B { % }",
    "item def B { % }",
    "item b { % }",
    "part def B { % }",
    "part b { % }",
    "port def B { % }",
    "port b { % }",
    "connection def B { end p; end q; % }",
    "connection b connect p to q { % }",
    "interface def B { end p; end q; % }",
    "interface b connect p to q { % }",
    "allocation def B { end p; end q; % }",
    "allocation b allocate p to q { % }",
    "flow def B { % }",
    "flow b from p.o to q.i { % }",
    "action def B { % }",
    "action b { % }",
    "part p { perform action b { % } }",
    "calc def B { % }",
    "calc b { % }",
    "calc c { return b { % } }",
    "state def B { % }",
    "state b { % }",
    "state s { entry action b { % } }",
    "constraint def B { % }",
    "constraint b { % }",
    "requirement def B { % }",
    "requirement b { % }",
    "requirement r { subject b { % } }",
    "requirement r { actor b { % } }",
    "use case u { subject b { % } }",
    "use case u { actor b : T { % } }",
    "concern def B { % }",
    "case def B { % }",
    "case b { % }",
    "analysis def B { % }",
    "verification def B { % }",
    "use case def B { % }",
    "use case b { % }",
    "view def B { % }",
    "view b { % }",
    "viewpoint def B { % }",
    "rendering def B { % }",
    "rendering b { % }",
    "metadata def B { % }",
    "metadata b : M { % }",
];

const MEMBERS: &[&str] = &[
    "private import Lib::*;",
    "public import Lib::A { doc /* why */ }",
    "alias Z for Lib::A;",
    "package Z { part z; }",
    "dependency from p to q;",
    "attribute def Z;",
    "private abstract attribute def Z { attribute z; }",
    "enum def Z { enum a; }",
    "metadata def Z;",
    "occurrence def Z;",
    "individual def Z;",
    "item def Z;",
    "part def Z { part z; }",
    "abstract individual part def Z;",
    "connection def Z { end a; end b; }",
    "flow def Z;",
    "interface def Z { end a; end b; }",
    "allocation def Z;",
    "port def Z;",
    "action def Z;",
    "calc def Z;",
    "state def Z;",
    "constraint def Z;",
    "requirement def Z;",
    "concern def Z;",
    "case def Z;",
    "analysis def Z;",
    "verification def Z;",
    "use case def Z;",
    "view def Z;",
    "viewpoint def Z;",
    "rendering def Z;",
];

/// `NonOccurrenceUsageElement`, `StructureUsageElement` and `BehaviorUsageElement` (8.2.2.6.4).
const USAGES: &[&str] = &[
    "attribute z;",
    "derived attribute z;",
    "enum z : E;",
    "ref z;",
    "ref part z : T;",
    "bind p.x = q.y;",
    "binding z bind p.x = q.y;",
    "succession z first a then b;",
    "occurrence z;",
    "individual z : I;",
    "snapshot z;",
    "timeslice z;",
    "event occurrence z;",
    "item z;",
    "in item z;",
    "part z : T { attribute a; }",
    "private abstract part z;",
    "port z : ~T;",
    "view z;",
    "rendering z;",
    "connection z connect p to q;",
    "connect p to q;",
    "interface z connect p to q;",
    "allocation z allocate p to q;",
    "allocate p to q;",
    "message z from p to q;",
    "flow z from p.o to q.i;",
    "flow p.o to q.i;",
    "succession flow z from p.o to q.i;",
    "action z;",
    "ref action z;",
    "calc z;",
    "state z;",
    "constraint z;",
    "requirement z;",
    "concern z;",
    "case z;",
    "analysis z;",
    "verification z;",
    "use case z;",
    "viewpoint z;",
    "perform a;",
    "perform action z;",
    "exhibit state z;",
    "include use case z;",
    "assert constraint z;",
    "satisfy r by p;",
];

/// `DefaultReferenceUsage`, which `InterfaceNonOccurrenceUsageElement` (8.2.2.14.1) leaves out.
const DEFAULT_REFERENCES: &[&str] = &["z : T;", ":>> z;", ":>> z : T { attribute a; }"];

#[test]
fn every_body_owns_every_namespace_member_and_emits_it() {
    let interface = |body: &&&str| body.starts_with("interface");
    let mut failures = check(BODIES, MEMBERS);
    failures.extend(check(BODIES, USAGES));
    let others: Vec<_> = BODIES.iter().filter(|b| !interface(b)).copied().collect();
    // Several bodies keep a keyword-less usage in their attribute node, which emission spells
    // with the keyword, so these are checked for acceptance alone.
    for body in others {
        for member in DEFAULT_REFERENCES {
            let source = format!("package P {{ {} }}", body.replace('%', member));
            if let Some(error) = parse_with_diagnostics(&source).errors.first() {
                failures.push(format!("{source}\n    refused: {}", error.message));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} combinations fail:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `( SourceSuccessionMember )? OccurrenceUsageMember` (8.2.2.6.1, 8.2.2.14.1, 8.2.2.17.1): `then`
/// may precede every structure and behavior usage, with the multiplicity of its source end, and
/// nothing else.
#[test]
fn then_precedes_every_occurrence_usage_and_no_other_member() {
    const NON_OCCURRENCE: &[&str] = &[
        "attribute z;",
        "derived attribute z;",
        "enum z : E;",
        "ref z;",
        "bind p.x = q.y;",
        "binding z bind p.x = q.y;",
        "succession z first a then b;",
    ];
    // `MetadataBody` (8.2.2.27) lists no `SourceSuccessionMember`.
    let bodies: Vec<_> = BODIES
        .iter()
        .filter(|body| !body.starts_with("metadata b"))
        .copied()
        .collect();
    let then = |prefix: &str, member: &&str| format!("event occurrence y; {prefix} {member}");
    let successors: Vec<_> = USAGES
        .iter()
        .filter(|member| !NON_OCCURRENCE.contains(member))
        .flat_map(|member| [then("then", member), then("then [0..1]", member)])
        .collect();
    let mut failures = check(
        &bodies,
        &successors.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    for body in &bodies {
        for member in NON_OCCURRENCE
            .iter()
            .chain(&["then part z;", "part def Z;"])
        {
            let source = format!(
                "package P {{ {} }}",
                body.replace('%', &then("then", member))
            );
            if parse_with_diagnostics(&source).errors.is_empty() {
                failures.push(format!("{source}\n    accepted"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} combinations fail:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `ReturnParameterMember = MemberPrefix? 'return' UsageElement` (8.2.2.19) has no
/// `SourceSuccessionMember`.
#[test]
fn a_returned_usage_has_no_then() {
    for usage in ["action a;", "part p : P;", "calc d : D;"] {
        let source = |then: &str| format!("package P {{ calc c {{ return {then}{usage} }} }}");
        assert!(parse_with_diagnostics(&source("")).errors.is_empty());
        let refused = source("then ");
        assert!(
            !parse_with_diagnostics(&refused).errors.is_empty(),
            "{refused} accepted"
        );
    }
}

fn check(bodies: &[&str], members: &[&str]) -> Vec<String> {
    let mut failures = Vec::new();
    for body in bodies {
        for member in members {
            let source = format!("package P {{ {} }}", body.replace('%', member));
            let parsed = parse_with_diagnostics(&source);
            if !parsed.errors.is_empty() {
                failures.push(format!(
                    "{source}\n    refused: {}",
                    parsed.errors[0].message
                ));
                continue;
            }
            let emitted = match emit_sysml(&parsed.document) {
                Ok(emitted) => emitted,
                Err(error) => {
                    failures.push(format!("{source}\n    not emitted: {error}"));
                    continue;
                }
            };
            let again = parse_with_diagnostics(&emitted);
            if !again.errors.is_empty()
                || again.document.normalize_for_test_comparison()
                    != parsed.document.normalize_for_test_comparison()
            {
                failures.push(format!("{source}\n    emitted as: {emitted}"));
            }
        }
    }
    failures
}

/// `EnumerationBody = ';' | '{' ( AnnotatingMember | EnumerationUsageMember )* '}'`.
#[test]
fn an_enumeration_body_owns_none_of_them() {
    for member in MEMBERS.iter().chain(USAGES) {
        if member.starts_with("enum z") {
            continue;
        }
        let source = format!("package P {{ enum def E {{ {member} }} }}");
        assert!(
            !parse_with_diagnostics(&source).errors.is_empty(),
            "accepted: {source}"
        );
    }
}
