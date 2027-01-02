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

/// `Typings = TypedBy ( ',' FeatureTyping )*` (SysML 2.0 8.2.2.6.5) gives every usage a list of
/// types. These usages parsed a single type of their own and refused the list.
#[test]
fn a_list_of_types_survives_a_round_trip() {
    let members = [
        "requirement def R { actor x : A, B; }",
        "use case def U { actor x : A, B; }",
        "use case def U { actor x defined by A, B; }",
        "use case def U { actor : A, B; }",
        "use case def U { actor <s> x : A, B [0..4] ordered :> q = y { attribute n; } }",
        "use case def U { actor x ::> y; }",
        "action def D { in x : A, B; }",
        "action def D { in : A, B; }",
        "action def D { out x defined by A, B; }",
        "action def D { inout x : A, B [0..*] nonunique = y; }",
        "action def D { in :>> x : A, B; }",
        "action def D { in action x : A, B; }",
        "constraint def C { in x : A, B; }",
        "port def P { in x : A, B; }",
        "action def D { accept x : A, B; }",
        "action def D { accept x defined by A, B via p; }",
        "action def D { accept x : A, B = y via p; }",
        "state def S { transition t first a accept x : A, B then b; }",
        "state def S { transition t first a do accept x : A, B via p then b; }",
        "state def S { transition t first a do action x : A, B then b; }",
        "state def S { transition t first a do action : A, B then b; }",
        "state def S { entry accept x : A, B; }",
        "action def D { succession x : A, B first a then b; }",
        "action def D { succession : A, B first a then b; }",
        "action def D { succession defined by A, B first a then b; }",
        "part def P { succession x : A, B first a then b; }",
        "part def P { binding x : A, B bind a = b; }",
        "part def P { binding : A, B bind a = b; }",
        "part def P { binding defined by A, B bind a = b; }",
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

/// A list needs a type after every comma, and `MetadataUsageDeclaration` (8.2.2.27) takes one
/// `OwnedFeatureTyping`, never a list.
#[test]
fn a_list_of_types_is_refused_where_the_grammar_has_none() {
    for member in [
        "use case def U { actor x : A,; }",
        "action def D { in x : A,; }",
        "action def D { accept x : A,; }",
        "action def D { succession x : A, first a then b; }",
        "part def P { binding x : A, bind a = b; }",
        "metadata x : A, B;",
    ] {
        let source = format!("package P {{ {member} }}");
        assert!(sysml_v2_parser::parse(&source).is_err(), "{member}");
    }
}
