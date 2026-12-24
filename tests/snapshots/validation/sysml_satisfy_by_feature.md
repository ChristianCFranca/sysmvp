# META
~~~ini
description=KerML 8.3.4.8.5 validateFeatureReferenceExpressionReferentIsFeature: the by operand of a satisfy is a feature reference, so it cannot name a definition
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.3.4.8.5 validateFeatureReferenceExpressionReferentIsFeature
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.8.5:validateFeatureReferenceExpressionReferentIsFeature
type=file
~~~
# SOURCE
~~~sysml
package Satisfaction {
    part def Vehicle;
    requirement def MaxMass {
        subject v : Vehicle;
    }
    part context {
        part car : Vehicle;
        requirement mass : MaxMass;
        // Conforming: `by` names a feature.
        satisfy mass by car;
        // Violating: `by` names a definition.
        satisfy mass by Vehicle;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_satisfy_by_feature.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 5 4) (end 12 5))
      )
      (diagnostic
        (severity error)
        (code "feature_reference_referent_not_feature")
        (source "semantic")
        (range (start 11 24) (end 11 31))
        (related-information
          (related
            (uri "memory://snapshot/sysml_satisfy_by_feature.md")
            (range (start 1 4) (end 1 21))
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
  (document "memory://snapshot/sysml_satisfy_by_feature.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 5 4) (end 12 5))
      )
      (diagnostic
        (severity error)
        (code "feature_reference_referent_not_feature")
        (source "semantic")
        (range (start 11 24) (end 11 31))
        (related-information
          (related
            (uri "memory://snapshot/sysml_satisfy_by_feature.md")
            (range (start 1 4) (end 1 21))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:98d5dbba3c1cad1394475279f49403cf202bdc7ac3a6e710cbf40e3af6b430a9"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "mass")) (satisfyTarget (reference "car")))))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "mass")) (satisfyTarget (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (kind featureTyping) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0))
      (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0))
      (authored-target "car")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (kind featureTyping) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfyTarget) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0)))
    (relationship (kind satisfyTarget) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")))
      (subtype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v")))
      (featured-by (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")))
      (type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))
      (subtype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car")))
      (featured-by (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context")))
      (type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")))
      (featured-by (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context")))
      (type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")) (scopes any))
    )
)
~~~
# SATISFACTIONS
~~~sexpr
(satisfactions
  (satisfy (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (verdict not-run) (claim undecided))
  (satisfy (id (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (verdict not-run) (claim undecided))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 3 20) (end 3 27)) (probe (position 3 20))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass::v"))) (kind featureTyping) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 9 16) (end 9 20)) (probe (position 9 16))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 11 16) (end 11 20)) (probe (position 11 16))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0) (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 9 24) (end 9 27)) (probe (position 9 24))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0) (authored-target "car")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 11 24) (end 11 31)) (probe (position 11 24))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (path (named (kind package) (name "Satisfaction")) (named (kind part) (name "context")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 6 19) (end 6 26)) (probe (position 6 19))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::car"))) (kind featureTyping) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/sysml_satisfy_by_feature.md") (range (start 7 27) (end 7 34)) (probe (position 7 27))
    (reference (id (source (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::context::mass"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_satisfy_by_feature.md") (qualified-name "Satisfaction::MaxMass")))))
    )
  )
)
~~~
