//! Authored registry of normative statements that are not OCL constraints.
//!
//! The generated constraint manifest owns the closed `derive*`/`check*`/`validate*` families that
//! refresh extracts from the pinned XMI. A specification also states validation rules in prose
//! ("must", "shall") and in its textual grammar. Those have no XMI identity, so they cannot be
//! refreshed; they are researched by hand and recorded here, each with the exact clause, page and
//! quotation from the pinned PDF. Snapshot reporting treats a registered statement like a manifest
//! rule: it needs one primary validation fixture with conforming and violating examples.
//!
//! Identity: `<spec>-<version>:<clause>:statement-<mapping id>`, where the prefix names a pinned
//! specification and the clause is the numbered heading that holds the quotation. The clause is
//! declared once, in the rule ID; the registry does not repeat it.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::SpecificationId;

/// The compatible schema understood by this crate.
pub const STATEMENTS_SCHEMA_VERSION: u32 = 1;

/// Repository-relative location of the authored registry.
pub const STATEMENTS_PATH: &str = "specifications/normative_statements.toml";

const STATEMENT_PREFIX: &str = "statement-";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NormativeStatementRegistry {
    pub schema_version: u32,
    #[serde(default, rename = "statement")]
    pub statements: Vec<NormativeStatement>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NormativeStatement {
    pub rule_id: String,
    pub kind: StatementKind,
    /// Title of the numbered clause, as printed in the pinned PDF.
    pub heading: String,
    /// Printed page number of the quotation in the pinned PDF.
    pub page: u32,
    /// The normative sentence or grammar production, verbatim.
    pub quote: String,
}

/// Where the specification states the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementKind {
    /// A "must"/"shall" sentence (or its equivalent) in the specification text.
    Prose,
    /// A textual-notation production or lexical rule.
    Grammar,
}

/// The parts of a statement rule ID, borrowed from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementIdentity<'a> {
    pub specification: SpecificationId,
    pub clause: &'a str,
    pub name: &'a str,
}

impl NormativeStatement {
    pub fn identity(&self) -> Option<StatementIdentity<'_>> {
        parse_statement_rule_id(&self.rule_id)
    }
}

/// Parses `<spec>-<version>:<clause>:statement-<id>`; `None` when any part is malformed.
pub fn parse_statement_rule_id(rule_id: &str) -> Option<StatementIdentity<'_>> {
    let mut parts = rule_id.split(':');
    let (prefix, clause, name) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let specification = SpecificationId::parse(prefix)?;
    let clause_ok = !clause.is_empty()
        && clause
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    let suffix = name.strip_prefix(STATEMENT_PREFIX)?;
    let name_ok = !suffix.is_empty()
        && suffix
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    (clause_ok && name_ok).then_some(StatementIdentity {
        specification,
        clause,
        name,
    })
}

impl NormativeStatementRegistry {
    pub fn load_toml(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: read failed: {error}", path.display()))?;
        Self::parse_toml(&text).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn parse_toml(text: &str) -> Result<Self, String> {
        let registry: Self = toml::from_str(text)
            .map_err(|error| format!("invalid statement registry TOML: {error}"))?;
        registry.validate()?;
        Ok(registry)
    }

    /// Rejects an unsupported schema, malformed or duplicate rule IDs, unsorted entries and
    /// empty provenance.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != STATEMENTS_SCHEMA_VERSION {
            return Err(format!(
                "unsupported statement registry schema {}; expected {STATEMENTS_SCHEMA_VERSION}",
                self.schema_version
            ));
        }
        let mut seen = BTreeSet::new();
        let mut previous: Option<&str> = None;
        for statement in &self.statements {
            let rule_id = statement.rule_id.as_str();
            if statement.identity().is_none() {
                return Err(format!(
                    "statement rule_id {rule_id:?} must be <spec>-<version>:<clause>:{STATEMENT_PREFIX}<id> with a pinned specification"
                ));
            }
            if !seen.insert(rule_id) {
                return Err(format!("duplicate statement rule_id {rule_id:?}"));
            }
            if previous.is_some_and(|previous| previous >= rule_id) {
                return Err(format!(
                    "statement rule_id {rule_id:?} is out of order; entries are sorted by rule_id"
                ));
            }
            previous = Some(rule_id);
            if statement.heading.trim().is_empty() || statement.quote.trim().is_empty() {
                return Err(format!("statement {rule_id:?} needs a heading and a quote"));
            }
            if statement.page == 0 {
                return Err(format!("statement {rule_id:?} needs its printed page"));
            }
        }
        Ok(())
    }

    pub fn find(&self, rule_id: &str) -> Option<&NormativeStatement> {
        self.statements
            .binary_search_by(|statement| statement.rule_id.as_str().cmp(rule_id))
            .ok()
            .map(|index| &self.statements[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = r#"
schema_version = 1

[[statement]]
rule_id = "sysml-2.0:7.21.4:statement-b1-034"
kind = "prose"
heading = "Satisfy Requirement Usages"
page = 136
quote = "A satisfy requirement usage can be declared without an explicit satisfying feature if it is nested in definition or usage."
"#;

    #[test]
    fn parses_and_finds_a_statement() {
        let registry = NormativeStatementRegistry::parse_toml(ENTRY).unwrap();
        let statement = registry.find("sysml-2.0:7.21.4:statement-b1-034").unwrap();
        let identity = statement.identity().unwrap();
        assert_eq!(identity.specification, SpecificationId::SysML20);
        assert_eq!(identity.clause, "7.21.4");
        assert_eq!(statement.kind, StatementKind::Prose);
        assert!(registry.find("sysml-2.0:7.21.4:statement-b1-035").is_none());
    }

    #[test]
    fn rejects_malformed_rule_ids() {
        for rule_id in [
            "sysml-2.1:7.21.4:statement-b1-034",
            "sysml-2.0:7.21.a:statement-b1-034",
            "sysml-2.0:7.21.4:validateSomething",
            "sysml-2.0:7.21.4:statement-B1-034",
            "sysml-2.0:7.21.4",
        ] {
            assert!(parse_statement_rule_id(rule_id).is_none(), "{rule_id}");
        }
    }

    #[test]
    fn rejects_duplicates_and_disorder() {
        let duplicate = format!("{ENTRY}{}", &ENTRY[ENTRY.find("[[statement]]").unwrap()..]);
        let error = NormativeStatementRegistry::parse_toml(&duplicate).unwrap_err();
        assert!(error.contains("duplicate"), "{error}");
        let disordered =
            ENTRY.replace("b1-034", "b1-035") + &ENTRY[ENTRY.find("[[statement]]").unwrap()..];
        let error = NormativeStatementRegistry::parse_toml(&disordered).unwrap_err();
        assert!(error.contains("out of order"), "{error}");
    }

    #[test]
    fn the_committed_registry_loads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(STATEMENTS_PATH);
        let registry = NormativeStatementRegistry::load_toml(&path).unwrap();
        assert!(!registry.statements.is_empty());
    }
}
