# META
~~~ini
description=KerML 8.3.4.13.2 validateElementFilterMembershipConditionIsBoolean for a constructor condition: the result of `new T(...)` is typed by T (8.3.4.8.2 ConstructorExpression), so a filter whose condition constructs a metadata definition does not have a Boolean result
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.4.13.2 validateElementFilterMembershipConditionIsBoolean
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.13.2:validateElementFilterMembershipConditionIsBoolean
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package FilterResults {
    metadata def Tagged {
        attribute flag : ScalarValues::Boolean;
    }

    // Conforming: a Boolean condition.
    package Accepted {
        filter (as Tagged).flag;
    }

    // Invalid: a constructor's result is typed by the type it instantiates, here a metadata
    // definition rather than Boolean.
    package Rejected {
        filter new Tagged(false);
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_import_filter")
        (source "semantic")
        (range (start 13 15) (end 13 32))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_import_filter")
        (source "semantic")
        (range (start 13 15) (end 13 32))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:09a677532da1ca6cedddebafd2742b1af7dbfd6be1bfbb157ae83a1f20ba1665") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (memberAccessOperand (reference "flag")) (typeCheckTarget (reference "Tagged")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Rejected"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (constructor-expression (result (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (invocationCallee (reference "Tagged")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (kind kerml-literal-boolean) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ScalarValues::Boolean")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind typeCheckTarget) (ordinal 0))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
  )
  (relationships
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind typeCheckTarget) (ordinal 0)))
    (relationship (kind invocationCallee) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::constructorEvaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::constructorEvaluations::result"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged"))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (form package-import) (state non-constant) (start 7 15) (end 7 31))
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Rejected"))) (form package-import) (state non-constant) (start 13 15) (end 13 32))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::constructorEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (type (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::constructorEvaluations::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralBooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralBooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag")))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (range (start 7 15) (end 7 31)) (probe (position 7 15))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind memberAccessOperand) (ordinal 0) (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (range (start 7 19) (end 7 25)) (probe (position 7 19))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Accepted"))) (kind typeCheckTarget) (ordinal 0) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (range (start 13 19) (end 13 25)) (probe (position 13 19))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (path (named (kind package) (name "FilterResults")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (range (start 2 25) (end 2 46)) (probe (position 2 25))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_constructor_result.md") (qualified-name "FilterResults::Tagged::flag"))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
)
~~~
