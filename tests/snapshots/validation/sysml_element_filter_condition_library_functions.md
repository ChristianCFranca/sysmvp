# META
~~~ini
description=KerML 8.3.4.13.2 validateElementFilterMembershipConditionIsModelLevelEvaluable over the functions a filter condition applies: only model-level evaluable Kernel Function Library functions keep it evaluable, so `~` and a calculation declared in the model make it not model-level evaluable while a cast and `not` do not
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.4.13.2 validateElementFilterMembershipConditionIsModelLevelEvaluable
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.13.2:validateElementFilterMembershipConditionIsModelLevelEvaluable
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package FilterEvaluability {
    metadata def Tagged {
        attribute flag : ScalarValues::Boolean;
    }
    calc def check { in x : ScalarValues::Boolean; return : ScalarValues::Boolean; }

    // Conforming: the cast and the metadata feature are model-level evaluable, and so is `not`.
    package Accepted {
        filter (as Tagged).flag;
        filter not (as Tagged).flag;
    }


    // Invalid: `~` is not a model-level evaluable library function, and neither is a calculation
    // declared in the model.
    package Rejected {
        filter ~(as Tagged).flag;
        filter check((as Tagged).flag);
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_element_filter_condition_library_functions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "filter_condition_not_model_level_evaluable")
        (source "semantic")
        (range (start 16 15) (end 16 32))
      )
      (diagnostic
        (severity error)
        (code "filter_condition_not_model_level_evaluable")
        (source "semantic")
        (range (start 17 15) (end 17 38))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_element_filter_condition_library_functions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "filter_condition_not_model_level_evaluable")
        (source "semantic")
        (range (start 16 15) (end 16 32))
      )
      (diagnostic
        (severity error)
        (code "filter_condition_not_model_level_evaluable")
        (source "semantic")
        (range (start 17 15) (end 17 38))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:981bbdf7cf42f9af933f1deb1dfc507dcf9d8584e1e6f254fb2ffac2226a538e") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (memberAccessOperand (reference "flag")) (memberAccessOperand (reference "flag")) (typeCheckTarget (reference "Tagged")) (typeCheckTarget (reference "Tagged")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (memberAccessOperand (reference "flag")) (memberAccessOperand (reference "flag")) (typeCheckTarget (reference "Tagged")) (typeCheckTarget (reference "Tagged")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (invocationCallee (reference "check")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ScalarValues::Boolean")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (kind calc-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)) (effective-identification (name "result") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default) (role return-parameter)) (relationships (featureTyping (reference "ScalarValues::Boolean")))))
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ScalarValues::Boolean") (direction in)))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 0))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 1))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 0))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 1))
      (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0))
      (authored-target "check")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
  )
  (relationships
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 0)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 0)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 1)))
    (relationship (kind invocationCallee) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (direction in) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (form package-import) (state non-constant) (start 8 15) (end 8 31))
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (form package-import) (state non-constant) (start 9 15) (end 9 35))
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (form package-import) (state unsupported) (start 16 15) (end 16 32))
    (filter (owner (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (form package-import) (state non-constant) (start 17 15) (end 17 38))
    (invocation (declaration (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (callee (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check"))) (supplied 1) (required 1) (start 17 15) (end 17 38))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (type (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))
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
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x")))
      (featured-by (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 1)))) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 8 15) (end 8 31)) (probe (position 8 15))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 0) (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 9 19) (end 9 35)) (probe (position 9 19))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind memberAccessOperand) (ordinal 1) (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 8 19) (end 8 25)) (probe (position 8 19))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 0) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 9 23) (end 9 29)) (probe (position 9 23))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Accepted"))) (kind typeCheckTarget) (ordinal 1) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 16 16) (end 16 32)) (probe (position 16 16))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 0) (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 17 21) (end 17 37)) (probe (position 17 21))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind memberAccessOperand) (ordinal 1) (authored-target "flag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 16 20) (end 16 26)) (probe (position 16 20))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 0) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 17 25) (end 17 31)) (probe (position 17 25))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Rejected"))) (kind typeCheckTarget) (ordinal 1) (authored-target "Tagged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 17 15) (end 17 20)) (probe (position 17 15))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind package) (name "Rejected")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind invocationCallee) (ordinal 0) (authored-target "check")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 2 25) (end 2 46)) (probe (position 2 25))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::Tagged::flag"))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 4 60) (end 4 81)) (probe (position 4 60))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (path (named (kind package) (name "FilterEvaluability")) (named (kind calc-def) (name "check")) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
  (query (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (range (start 4 28) (end 4 49)) (probe (position 4 28))
    (reference (id (source (node (document "memory://snapshot/sysml_element_filter_condition_library_functions.md") (qualified-name "FilterEvaluability::check::x"))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
)
~~~
