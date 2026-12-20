# META
~~~ini
description=A subsetted feature must be accessible from the subsetting feature's featuring types; subsetting a nested feature of an unrelated definition is an error (KerML 8.3.3.3.10 validateSubsettingFeaturingTypes)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateSubsettingFeaturingTypes
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.3.3.10:validateSubsettingFeaturingTypes
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package Accessible {
    part def A { part x; }
    part def Inside :> A {
        part y :> A::x;
    }
    part def Outside {
        part y :> A::x;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_subsetting_target_accessible_error.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "subsetting_target_not_accessible")
        (source "semantic")
        (range (start 6 18) (end 6 22))
        (related-information
          (related
            (uri "memory://snapshot/kerml_subsetting_target_accessible_error.md")
            (range (start 1 17) (end 1 24))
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
  (document "memory://snapshot/kerml_subsetting_target_accessible_error.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "subsetting_target_not_accessible")
        (source "semantic")
        (range (start 6 18) (end 6 22))
        (related-information
          (related
            (uri "memory://snapshot/kerml_subsetting_target_accessible_error.md")
            (range (start 1 17) (end 1 24))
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:f15e073b68db1c9f962be08e85048de50e584a2e44d21854a0140cc3c258f75a") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "A")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "A::x")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "A::x")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (kind specialization) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (kind subsetting) (ordinal 0))
      (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (kind subsetting) (ordinal 0))
      (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (kind specialization) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (kind subsetting) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (kind subsetting) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y")) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside")))
      (supertype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (range (start 2 23) (end 2 24)) (probe (position 2 23))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside"))) (kind specialization) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (range (start 3 18) (end 3 22)) (probe (position 3 18))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Inside::y"))) (kind subsetting) (ordinal 0) (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (range (start 6 18) (end 6 22)) (probe (position 6 18))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::Outside::y"))) (kind subsetting) (ordinal 0) (authored-target "A::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_target_accessible_error.md") (qualified-name "Accessible::A::x")))))
    )
  )
)
~~~
