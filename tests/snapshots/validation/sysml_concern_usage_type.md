# META
~~~ini
description=SysML 8.3.21 ConcernUsage::concernDefinition : ConcernDefinition [0..1] redefines requirementDefinition, so a concern usage typed by a plain requirement definition has no valid concernDefinition (the Pilot reports it as validateRequirementUsageType_)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.21 ConcernUsage::concernDefinition
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.21:ConcernUsage::concernDefinition
type=file
~~~
# SOURCE
~~~sysml
package Concerns {
    concern def Noise;
    requirement def Quiet;
    part def Home {
        // Conforming: a concern typed by a concern definition.
        concern noise : Noise;
        // Violating: a concern typed by a requirement definition that is not a concern definition.
        concern quiet : Quiet;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_concern_usage_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 7 8) (end 7 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_concern_usage_type.md")
            (range (start 2 4) (end 2 26))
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
  (document "memory://snapshot/sysml_concern_usage_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 7 8) (end 7 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_concern_usage_type.md")
            (range (start 2 4) (end 2 26))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:54050403b213de6aaab459f880dcb4a92cf6635d20c4100eeba374f4efa67408"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (kind concern) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Noise")))))
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (kind concern) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Quiet")))))
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet"))) (kind requirement-def) (membership (kind owning) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (kind featureTyping) (ordinal 0))
      (authored-target "Noise")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")))))
    (reference (id (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (kind featureTyping) (ordinal 0))
      (authored-target "Quiet")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise")))
      (featured-by (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home")))
      (type (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet")))
      (featured-by (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home")))
      (type (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")))
      (subtype (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")))
      (subtype (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_concern_usage_type.md") (range (start 5 24) (end 5 29)) (probe (position 5 24))
    (reference (id (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::noise"))) (kind featureTyping) (ordinal 0) (authored-target "Noise")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Noise")))))
    )
  )
  (query (document "memory://snapshot/sysml_concern_usage_type.md") (range (start 7 24) (end 7 29)) (probe (position 7 24))
    (reference (id (source (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Home::quiet"))) (kind featureTyping) (ordinal 0) (authored-target "Quiet")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_concern_usage_type.md") (qualified-name "Concerns::Quiet")))))
    )
  )
)
~~~
