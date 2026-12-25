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

#[test]
fn every_body_owns_every_namespace_member_and_emits_it() {
    let mut failures = Vec::new();
    for body in BODIES {
        for member in MEMBERS {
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
    assert!(
        failures.is_empty(),
        "{} of {} combinations fail:\n{}",
        failures.len(),
        BODIES.len() * MEMBERS.len(),
        failures.join("\n")
    );
}

/// `EnumerationBody = ';' | '{' ( AnnotatingMember | EnumerationUsageMember )* '}'`.
#[test]
fn an_enumeration_body_owns_none_of_them() {
    for member in MEMBERS {
        let source = format!("package P {{ enum def E {{ {member} }} }}");
        assert!(
            !parse_with_diagnostics(&source).errors.is_empty(),
            "accepted: {source}"
        );
    }
}
