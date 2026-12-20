# META
~~~ini
description=SysML 8.3.6 validateAttributeUsageType_: a variant of a part variation is implicitly typed by it, so an attribute variant has a non-attribute type
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=SysML 8.3.7.3 validateAttributeUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.7.3:validateAttributeUsageType_
type=file
~~~
# SOURCE
~~~sysml
package Variants {
    part def Engine;
    part def V6 :> Engine;
    variation part def EngineChoice :> Engine {
        // Conforming: a part variant of a part variation.
        variant part v6 : V6;
        // Violating: an attribute variant is implicitly typed by the part variation.
        variant attribute v8;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_variant_usage_kind.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 7 16) (end 7 29))
        (related-information
          (related
            (uri "memory://snapshot/sysml_variant_usage_kind.md")
            (range (start 3 4) (end 8 5))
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
  (document "memory://snapshot/sysml_variant_usage_kind.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 7 16) (end 7 29))
        (related-information
          (related
            (uri "memory://snapshot/sysml_variant_usage_kind.md")
            (range (start 3 4) (end 8 5))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:b016c1a95b1c494237abd2494691dda0d2d741e2e260e49f0089cc5fd32477a9"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice"))) (kind part-def) (membership (kind owning) (visibility default)) (facts (modifiers variation) (implied-modifiers abstract)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Engine")))))
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6"))) (kind part) (membership (kind owning) (visibility default) (role variant)) (authored (membership (kind owning) (visibility default) (role variant)) (relationships (featureTyping (reference "V6")))))
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v8"))) (kind attribute) (membership (kind owning) (visibility default) (role variant)))
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Engine")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice"))) (kind specialization) (ordinal 0))
      (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")))))
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6"))) (kind featureTyping) (ordinal 0))
      (authored-target "V6")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")))))
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (kind specialization) (ordinal 0))
      (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice"))) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice"))) (kind specialization) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6"))) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (kind specialization) (ordinal 0)))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")))
      (subtype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice")))
      (supertype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6")))
      (type (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")))
      (supertype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_variant_usage_kind.md") (range (start 3 39) (end 3 45)) (probe (position 3 39))
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice"))) (kind specialization) (ordinal 0) (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")))))
    )
  )
  (query (document "memory://snapshot/sysml_variant_usage_kind.md") (range (start 5 26) (end 5 28)) (probe (position 5 26))
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::EngineChoice::v6"))) (kind featureTyping) (ordinal 0) (authored-target "V6")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6")))))
    )
  )
  (query (document "memory://snapshot/sysml_variant_usage_kind.md") (range (start 2 19) (end 2 25)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::V6"))) (kind specialization) (ordinal 0) (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_variant_usage_kind.md") (qualified-name "Variants::Engine")))))
    )
  )
)
~~~
