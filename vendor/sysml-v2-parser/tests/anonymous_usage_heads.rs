//! A usage may leave its name out and open with its `FeatureSpecializationPart`.
//!
//! `UsageDeclaration = Identification FeatureSpecializationPart?` (SysML 8.2.2.6.2), both halves of
//! `Identification` (8.2.2.2) are optional, and every clause has a word and a symbol: `redefines`
//! or `:>>`, `subsets` or `:>`, `references` or `::>`, `defined by` or `:`.

use std::collections::BTreeSet;

use sysml_v2_parser::ast::visit::Visitor;
use sysml_v2_parser::ast::{DeclarationName, QualifiedReferenceId};
use sysml_v2_parser::parse_with_diagnostics;

const KINDS: &[&str] = &[
    "attribute",
    "enum",
    "occurrence",
    "individual",
    "snapshot",
    "timeslice",
    "event occurrence",
    "item",
    "part",
    "port",
    "view",
    "rendering",
    "connection",
    "interface",
    "allocation",
    "message",
    "flow",
    "succession flow",
    "action",
    "calc",
    "state",
    "constraint",
    "requirement",
    "concern",
    "case",
    "analysis",
    "verification",
    "use case",
    "viewpoint",
    "perform action",
    "exhibit state",
    "include use case",
    "assert constraint",
    "ref",
    "ref part",
];

/// Each head with the number of features and types it refers to.
const HEADS: &[(&str, usize)] = &[
    ("redefines x", 1),
    ("subsets x", 1),
    ("references x", 1),
    ("defined by T", 1),
    (":>> x", 1),
    (":> x", 1),
    ("::> x", 1),
    (": T", 1),
    ("<'S'> redefines x", 1),
    ("redefines x subsets y references z", 3),
    ("redefines x, y", 2),
    ("redefines x [2]", 1),
    ("redefines x : T", 2),
    ("subsets x : T", 2),
    ("references x : T", 2),
    ("[2] redefines x", 1),
    ("[2] :>> x", 1),
    ("[2] : T", 1),
    ("[2] redefines x : T", 2),
];

#[derive(Default)]
struct Head {
    names: usize,
    targets: BTreeSet<QualifiedReferenceId>,
}

impl Visitor for Head {
    fn visit_declaration_name(&mut self, _: &DeclarationName) {
        self.names += 1;
    }

    fn visit_qualified_reference(&mut self, target: &QualifiedReferenceId) {
        self.targets.insert(*target);
    }
}

#[test]
fn every_usage_kind_keeps_every_anonymous_head() {
    let mut failures = Vec::new();
    for owner in ["package P { % }", "part p { % }"] {
        for kind in KINDS {
            for (head, targets) in HEADS {
                for body in [";", " { doc /* why */ }"] {
                    let source = owner.replace('%', &format!("{kind} {head}{body}"));
                    let parsed = parse_with_diagnostics(&source);
                    if let Some(error) = parsed.errors.first() {
                        failures.push(format!("{source}: {}", error.message));
                        continue;
                    }
                    let mut read = Head::default();
                    read.visit_root_namespace(&parsed.document.root);
                    // The owner's name, and the short name when there is one.
                    let names = 1 + usize::from(head.starts_with('<'));
                    if read.names != names || read.targets.len() != *targets {
                        failures.push(format!(
                            "{source}: {} names and {} targets",
                            read.names,
                            read.targets.len()
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} fail:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn a_specialization_word_without_a_target_is_a_reserved_name() {
    for source in [
        "package P { part redefines; }",
        "package P { action subsets : T; }",
    ] {
        assert!(
            !parse_with_diagnostics(source).errors.is_empty(),
            "{source} names the usage with a reserved word"
        );
    }
}
