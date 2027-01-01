# META
~~~ini
description=A global qualification starts in the global namespace, which keeps the standard-library root a workspace package of the same name shadows; with homonymous roots, $::A::b resolves when exactly one root has b and is ambiguous when several do
specification=OMG SysML 2.0 Language (formal/26-03-02); OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=Global qualification `$::` (KerML 8.2.3.5 Name Resolution); the global namespace contains every root namespace, the model libraries included (SysML 7.5.5 Root Namespaces)
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Parts {
    part def Part;
    part def Local;
    // Conforming: only the library root `Parts` has `parts`.
    part a :> $::Parts::parts;
    // Conforming: only the workspace root `Parts` has `Local`.
    part b : $::Parts::Local;
    // Violating: both homonymous roots have `Part`.
    part c : $::Parts::Part;
    // Violating: neither root has `nothing`.
    part d :> $::Parts::nothing;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/global_qualification_shadowed_library_root.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "ambiguous_reference")
        (source "semantic")
        (range (start 8 13) (end 8 27))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/parts.md")
            (range (start 18 1) (end 71 2))
          )
          (related
            (uri "memory://snapshot/global_qualification_shadowed_library_root.md")
            (range (start 1 4) (end 1 18))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_reference")
        (source "semantic")
        (range (start 10 14) (end 10 31))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/global_qualification_shadowed_library_root.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "ambiguous_reference")
        (source "semantic")
        (range (start 8 13) (end 8 27))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/parts.md")
            (range (start 18 1) (end 71 2))
          )
          (related
            (uri "memory://snapshot/global_qualification_shadowed_library_root.md")
            (range (start 1 4) (end 1 18))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_reference")
        (source "semantic")
        (range (start 10 14) (end 10 31))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:240df0ef75a95b22849915c0286f0ac16faa0a6749801f5da0006282ee75143f") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Part"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "$::Parts::parts")))))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "$::Parts::Local")))))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::c"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "$::Parts::Part")))))
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::d"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "$::Parts::nothing")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (kind subsetting) (ordinal 0))
      (authored-target "$::Parts::parts")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")))))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (kind featureTyping) (ordinal 0))
      (authored-target "$::Parts::Local")
      (outcome (status resolved) (target (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")))))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::c"))) (kind featureTyping) (ordinal 0))
      (authored-target "$::Parts::Part")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Part")))))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::d"))) (kind subsetting) (ordinal 0))
      (authored-target "$::Parts::nothing")
      (outcome (status unresolved)))
  )
  (relationships
    (relationship (kind subsetting) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (target (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Part"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::c"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::d"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Part")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b")))
      (type (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")) (provenance authored))
      (effective-type (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::c")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::d")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/global_qualification_shadowed_library_root.md") (range (start 4 14) (end 4 29)) (probe (position 4 14))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::a"))) (kind subsetting) (ordinal 0) (authored-target "$::Parts::parts")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")))))
    )
  )
  (query (document "memory://snapshot/global_qualification_shadowed_library_root.md") (range (start 6 13) (end 6 28)) (probe (position 6 13))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::b"))) (kind featureTyping) (ordinal 0) (authored-target "$::Parts::Local")
      (outcome (status resolved) (target (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Local")))))
    )
  )
  (query (document "memory://snapshot/global_qualification_shadowed_library_root.md") (range (start 8 13) (end 8 27)) (probe (position 8 13))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::c"))) (kind featureTyping) (ordinal 0) (authored-target "$::Parts::Part")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::Part")))))
    )
  )
  (query (document "memory://snapshot/global_qualification_shadowed_library_root.md") (range (start 10 14) (end 10 31)) (probe (position 10 14))
    (reference (id (source (node (document "memory://snapshot/global_qualification_shadowed_library_root.md") (qualified-name "Parts::d"))) (kind subsetting) (ordinal 0) (authored-target "$::Parts::nothing")
      (outcome (status unresolved)))
    )
  )
)
~~~
