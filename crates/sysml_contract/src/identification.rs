//! Publication-borrowed effective identification and its naming provenance.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveName<'a> {
    Resolved(&'a str),
    Absent,
    Unresolved,
    NonConverged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveNameProvenance {
    /// The element's own authored identification, or none.
    Declared,
    /// The first redefined feature supplies both naming components (KerML 8.3.3.3.4).
    FirstRedefinition,
    /// The action a perform usage performs supplies the identification. The use case of an
    /// `include` and the state of an `exhibit` are performed actions too (SysML
    /// `PerformActionUsage::namingFeature`).
    PerformedAction,
    /// The constraint, concern or requirement that a `require`, `assume`, `frame` or `verify`
    /// references supplies the identification (SysML `ConstraintUsage::namingFeature`).
    RequirementConstraint,
    /// The original port definition supplies the conjugated identification.
    OriginalPortDefinition,
    /// The feature a `variant <feature>;` member references supplies the identification
    /// (SysML `Usage::namingFeature` of a variant).
    VariantReference,
}

/// Semantic identification, separate from the syntax-owned authored names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveIdentification<'a> {
    pub name: EffectiveName<'a>,
    pub short_name: EffectiveName<'a>,
    pub provenance: EffectiveNameProvenance,
}
