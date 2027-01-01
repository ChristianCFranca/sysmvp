# META
~~~ini
description=SysML 8.3.18.2 validateExhibitStateUsageReference requires the featureTarget of the referencedFeature of an ExhibitStateUsage ownedReferenceSubsetting to be a StateUsage
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.18.2 validateExhibitStateUsageReference
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.18.2:validateExhibitStateUsageReference
type=file
~~~
# SOURCE
~~~sysml
package States {
    part def Base {
        state operating;
        action inner;
    }
    part def Holder {
        part base : Base;
        // Conforming: the exhibited feature is a state usage.
        exhibit base.operating;

        // Invalid: the exhibited feature is an action usage, not a state usage.
        exhibit base.inner;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_exhibit_state_usage_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "exhibit_target_invalid_kind")
        (source "semantic")
        (range (start 11 16) (end 11 26))
        (related-information
          (related
            (uri "memory://snapshot/sysml_exhibit_state_usage_reference.md")
            (range (start 3 8) (end 3 21))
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
  (document "memory://snapshot/sysml_exhibit_state_usage_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "exhibit_target_invalid_kind")
        (source "semantic")
        (range (start 11 16) (end 11 26))
        (related-information
          (related
            (uri "memory://snapshot/sysml_exhibit_state_usage_reference.md")
            (range (start 3 8) (end 3 21))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:41ddfd29a2c7e0fa268301bed35ded11c3f1831c64c7f5dc4b25f9c59c7c0d17"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (kind exhibit-state) (membership (kind feature) (visibility default)) (effective-identification (name "operating") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "base::operating")))))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (kind exhibit-state) (membership (kind feature) (visibility default)) (effective-identification (name "inner") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "base::inner")))))
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Base")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "base::operating")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating")))))
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "base::inner")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner")))))
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (kind featureTyping) (ordinal 0))
      (authored-target "Base")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")))))
  )
  (relationships
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner"))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating"))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")))
      (subtype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner")))
      (featured-by (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")))
      (subtype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating")))
      (featured-by (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")))
      (subtype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder")))
      (supertype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder")))
      (supertype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base")))
      (featured-by (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder")))
      (type (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (range (start 8 16) (end 8 30)) (probe (position 8 16))
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "base::operating")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::operating")))))
    )
  )
  (query (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (range (start 11 16) (end 11 26)) (probe (position 11 16))
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (anonymous (kind exhibit-state) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0) (authored-target "base::inner")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base::inner")))))
    )
  )
  (query (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (range (start 6 20) (end 6 24)) (probe (position 6 20))
    (reference (id (source (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Holder::base"))) (kind featureTyping) (ordinal 0) (authored-target "Base")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_exhibit_state_usage_reference.md") (qualified-name "States::Base")))))
    )
  )
)
~~~
