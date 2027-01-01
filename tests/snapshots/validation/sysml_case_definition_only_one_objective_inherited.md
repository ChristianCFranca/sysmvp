# META
~~~ini
description=SysML 8.3.22.2 validateCaseDefinitionOnlyOneObjective counts the inherited featureMemberships: a CaseDefinition that inherits two ObjectiveMemberships violates it without owning one
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.22.2 validateCaseDefinitionOnlyOneObjective
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.22.2:validateCaseDefinitionOnlyOneObjective
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Roles {
    // Conforming: the specialization inherits one objective and redefines it with its own.
    case def Single {
        objective 'first';
    }
    case def Refined :> Single {
        objective refined;
    }

    // Invalid: two objective memberships, owned.
    case def Double {
        objective 'first';
        objective second;
    }

    // Invalid: the same two objective memberships, inherited.
    case def Inherits :> Double;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "duplicate_role_member")
        (source "semantic")
        (range (start 12 8) (end 12 25))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md")
            (range (start 11 8) (end 11 26))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "duplicate_role_member")
        (source "semantic")
        (range (start 16 4) (end 16 32))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md")
            (range (start 11 8) (end 11 26))
          )
        )
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "duplicate_role_member")
        (source "semantic")
        (range (start 12 8) (end 12 25))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md")
            (range (start 11 8) (end 11 26))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "duplicate_role_member")
        (source "semantic")
        (range (start 16 4) (end 16 32))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md")
            (range (start 11 8) (end 11 26))
          )
        )
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:ff743a0defe884669f1f89a4cf538d34e6e130d0e9f10142256fd8150fcb22a1") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double"))) (kind case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (kind case-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Double")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (kind case-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Single")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single"))) (kind case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (kind specialization) (ordinal 0))
      (authored-target "Double")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (kind specialization) (ordinal 0))
      (authored-target "Single")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (kind specialization) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (kind specialization) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first"))) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::first")))
      (featured-by (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double::second")))
      (featured-by (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined")))
      (featured-by (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single::first")))
      (featured-by (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined::refined")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (range (start 16 25) (end 16 31)) (probe (position 16 25))
    (reference (id (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Inherits"))) (kind specialization) (ordinal 0) (authored-target "Double")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Double")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (range (start 5 24) (end 5 30)) (probe (position 5 24))
    (reference (id (source (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Refined"))) (kind specialization) (ordinal 0) (authored-target "Single")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_definition_only_one_objective_inherited.md") (qualified-name "Roles::Single")))))
    )
  )
)
~~~
