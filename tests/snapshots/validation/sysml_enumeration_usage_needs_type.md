# META
~~~ini
description=An enum usage must be typed by exactly one enumeration definition, and no library default supplies one, so an enum usage with no type and no value is an error (SysML 8.3.6 validateEnumerationUsageType)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateEnumerationUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.6:validateEnumerationUsageType
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package EnumerationTypes {
    enum def Color { red; green; }
    enum good : Color;
    enum valued = Color::red;
    enum bad;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_enumeration_usage_needs_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 13))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_enumeration_usage_needs_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 13))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:a8f90769ede4c61a445e1f5321a009e83de2d4155b092653fd11f35239f82b92") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (kind enum-def) (membership (kind owning) (visibility default)) (facts (implied-modifiers abstract variation)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::bad"))) (kind enum) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (kind enum) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Color")))))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::valued"))) (kind enum) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (result (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (expressionOperand (reference "Color::red")))))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (kind featureTyping) (ordinal 0))
      (authored-target "Color")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))))
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "Color::red")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::bad"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::valued"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::valued"))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (state non-constant))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::green")))
      (featured-by (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))
      (type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")))
      (featured-by (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))
      (type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::bad")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good")))
      (type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::valued")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (source inherited) (from (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))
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
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (source inherited) (from (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::valued")) (scopes any feature))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))) (feature-reference "Color::red" (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (range (start 2 16) (end 2 21)) (probe (position 2 16))
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::good"))) (kind featureTyping) (ordinal 0) (authored-target "Color")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color")))))
    )
  )
  (query (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (range (start 3 18) (end 3 28)) (probe (position 3 18))
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (path (named (kind package) (name "EnumerationTypes")) (named (kind enum) (name "valued")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "Color::red")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_usage_needs_type.md") (qualified-name "EnumerationTypes::Color::red")))))
    )
  )
)
~~~
