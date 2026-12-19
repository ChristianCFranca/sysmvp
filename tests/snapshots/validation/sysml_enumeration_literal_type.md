# META
~~~ini
description=SysML 8.3.6 validateEnumerationUsageType_: an enumerated value is typed by exactly its owning enumeration definition
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=SysML 8.3.6 EnumerationUsage::enumerationDefinition
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.6:EnumerationUsage::enumerationDefinition
type=file
~~~
# SOURCE
~~~sysml
package Enumerations {
    attribute def Code;
    enum def State {
        // Conforming: an enumerated value is typed by its owning enumeration definition only.
        enum on;
        // Violating: an enumerated value typed by another attribute definition.
        enum off : Code;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_enumeration_literal_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 6 8) (end 6 24))
        (related-information
          (related
            (uri "memory://snapshot/sysml_enumeration_literal_type.md")
            (range (start 1 4) (end 1 23))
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
  (document "memory://snapshot/sysml_enumeration_literal_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 6 8) (end 6 24))
        (related-information
          (related
            (uri "memory://snapshot/sysml_enumeration_literal_type.md")
            (range (start 1 4) (end 1 23))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:6cb73769a66387b159d768c251c39e2f32624fd27004fac86d64aede90cf984b"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State"))) (kind enum-def) (membership (kind owning) (visibility default)) (facts (implied-modifiers abstract variation)))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (kind enum-literal) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Code")))))
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::on"))) (kind enum-literal) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (kind featureTyping) (ordinal 0))
      (authored-target "Code")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::on"))) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::on"))) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")))
      (subtype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")))
      (subtype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::on")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off")))
      (featured-by (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")))
      (type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")) (provenance authored))
      (type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::on")))
      (featured-by (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")))
      (type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (provenance implied))
      (effective-type (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_enumeration_literal_type.md") (range (start 6 19) (end 6 23)) (probe (position 6 19))
    (reference (id (source (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::State::off"))) (kind featureTyping) (ordinal 0) (authored-target "Code")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_enumeration_literal_type.md") (qualified-name "Enumerations::Code")))))
    )
  )
)
~~~
