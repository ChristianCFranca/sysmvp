# META
~~~ini
description=A rendering usage is typed by exactly one rendering definition; every comma-separated type is kept, so two types are an error (SysML 8.3.27 validateRenderingUsageType)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateRenderingUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.27.4:validateRenderingUsageType
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package RenderingTypes {
    rendering def RD1;
    rendering def RD2;
    rendering good : RD1;
    rendering bad : RD1, RD2;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_rendering_usage_one_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 29))
        (related-information
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 1 4) (end 1 22))
          )
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 2 4) (end 2 22))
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
  (document "memory://snapshot/sysml_rendering_usage_one_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 29))
        (related-information
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 1 4) (end 1 22))
          )
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 2 4) (end 2 22))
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:913fd9f8ddfbe79bdf78c53ab5f600ff08628d1062d00474af84a3cc3c92dc10") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1"))) (kind rendering-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2"))) (kind rendering-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind rendering) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "RD1")) (featureTyping (reference "RD2")))))
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (kind rendering) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "RD1")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 0))
      (authored-target "RD1")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")))))
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 1))
      (authored-target "RD2")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")))))
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (kind featureTyping) (ordinal 0))
      (authored-target "RD1")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad")))
      (type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (provenance authored))
      (type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))))
      (effective-type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good")))
      (type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))))
      (effective-type (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_rendering_usage_one_type.md") (range (start 4 20) (end 4 23)) (probe (position 4 20))
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 0) (authored-target "RD1")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")))))
    )
  )
  (query (document "memory://snapshot/sysml_rendering_usage_one_type.md") (range (start 4 25) (end 4 28)) (probe (position 4 25))
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::bad"))) (kind featureTyping) (ordinal 1) (authored-target "RD2")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD2")))))
    )
  )
  (query (document "memory://snapshot/sysml_rendering_usage_one_type.md") (range (start 3 21) (end 3 24)) (probe (position 3 21))
    (reference (id (source (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::good"))) (kind featureTyping) (ordinal 0) (authored-target "RD1")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_rendering_usage_one_type.md") (qualified-name "RenderingTypes::RD1")))))
    )
  )
)
~~~
