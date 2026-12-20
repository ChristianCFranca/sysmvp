# META
~~~ini
description=KerML 8.2.4.3.2 OwnedFeatureChain: every segment of a dotted feature chain is a chainingFeature, so it must name a Feature; a chain that starts from a definition names no feature (the OMG Pilot 0.64.0 reports Couldn't resolve reference to Feature)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.2.4.3.2 OwnedFeatureChain
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.2.4.3.2:OwnedFeatureChain
type=file
~~~
# SOURCE
~~~sysml
package Chains {
    part def A { part x; }
    part a : A;
    // Invalid: a chain whose first segment is a definition, not a feature.
    part p :> A.x;
    // Conforming: a chain from a feature, and a qualified name to the definition's member.
    part q :> a.x;
    part def B :> A { part r :> A::x; }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 1 17) (end 1 24))
      )
      (diagnostic
        (severity error)
        (code "feature_chain_segment_not_feature")
        (source "semantic")
        (range (start 4 14) (end 4 17))
        (related-information
          (related
            (uri "memory://snapshot/sysml_feature_chain_segment_is_feature.md")
            (range (start 1 4) (end 1 26))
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
  (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 1 17) (end 1 24))
      )
      (diagnostic
        (severity error)
        (code "feature_chain_segment_not_feature")
        (source "semantic")
        (range (start 4 14) (end 4 17))
        (related-information
          (related
            (uri "memory://snapshot/sysml_feature_chain_segment_is_feature.md")
            (range (start 1 4) (end 1 26))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:cfe8b66830aa929e3b91c457636b9b4a957d74a9110e9f707e4e6578b06a2a1a"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "A")))))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "A::x")))))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "A")))))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "A::x")))))
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "a::x")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (kind specialization) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (kind subsetting) (ordinal 0))
      (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a"))) (kind featureTyping) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p"))) (kind subsetting) (ordinal 0))
      (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q"))) (kind subsetting) (ordinal 0))
      (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (kind specialization) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p"))) (kind subsetting) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))
      (subtype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))
      (featured-by (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))
      (subtype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B")))
      (supertype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r")))
      (featured-by (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B")))
      (supertype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a")))
      (type (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p")))
      (supertype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q")))
      (supertype (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (range (start 7 18) (end 7 19)) (probe (position 7 18))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B"))) (kind specialization) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))))
    )
  )
  (query (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (range (start 7 32) (end 7 36)) (probe (position 7 32))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::B::r"))) (kind subsetting) (ordinal 0) (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
    )
  )
  (query (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (range (start 2 13) (end 2 14)) (probe (position 2 13))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::a"))) (kind featureTyping) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A")))))
    )
  )
  (query (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (range (start 4 14) (end 4 17)) (probe (position 4 14))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::p"))) (kind subsetting) (ordinal 0) (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
    )
  )
  (query (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (range (start 6 14) (end 6 17)) (probe (position 6 14))
    (reference (id (source (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::q"))) (kind subsetting) (ordinal 0) (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_feature_chain_segment_is_feature.md") (qualified-name "Chains::A::x")))))
    )
  )
)
~~~
