//! `ValuePart` and body of the usages whose parsers used to stop at the declaration.

/// `= value` on every usage that takes a `ValuePart`, and the bodies that `assign`, `terminate` and
/// `stakeholder` take, reach the AST and survive emission.
#[test]
fn value_parts_and_bodies_survive_a_round_trip() {
    let members = [
        "state x : S = y;",
        "constraint x : C = y;",
        "concern x : C = y;",
        "viewpoint x : V = y;",
        "use case x : U = y;",
        "verification x : V = y;",
        "analysis x : A = y;",
        "case x : K = y;",
        "part def P { exhibit state x : S = y; }",
        "part def P { exhibit s = y; }",
        "part def P { assert constraint x : C = y; }",
        "use case def U { include use case x : U = y; }",
        "use case def U { include u default y; }",
        "view v { render rendering x : R = y; }",
        "action def A { accept x : I = y; }",
        "action def A { accept x : I = y via p; }",
        "state def S { transition t first a accept x : I = y then b; }",
        "action def A { assign x := 1 { attribute n = y; } }",
        "action def A { terminate x { attribute n = y; } }",
        "requirement def R { frame concern ::> c; }",
        "requirement def R { frame concern x : C ::> c; }",
        "requirement def R { stakeholder x : P [1..2] :> q = y; }",
        "requirement def R { stakeholder #T x { attribute n = y; } }",
        "requirement def R { private stakeholder <s> x; }",
        "requirement def R { stakeholder :>> x; }",
        "requirement def R { stakeholder A::B; }",
    ];
    for member in members {
        let source = format!("package P {{ {member} }}");
        let document =
            sysml_v2_parser::parse(&source).unwrap_or_else(|e| panic!("{member}: {e:?}"));
        let emitted =
            sysml_v2_parser::emit_sysml(&document).unwrap_or_else(|e| panic!("{member}: {e:?}"));
        let words = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(words(&emitted), words(&source), "{member}");
    }
}

/// The reference forms have no `ValuePart` (`RequirementConstraintUsage`, `AssertConstraintUsage`),
/// and a payload takes one only after a specialization (`PayloadFeature`).
#[test]
fn a_value_is_refused_where_the_grammar_has_none() {
    for member in [
        "requirement def R { require c = y; }",
        "part def P { assert c = y; }",
        "view v { render r = y; }",
        "action def A { accept x = y; }",
    ] {
        let source = format!("package P {{ {member} }}");
        assert!(sysml_v2_parser::parse(&source).is_err(), "{member}");
    }
}
