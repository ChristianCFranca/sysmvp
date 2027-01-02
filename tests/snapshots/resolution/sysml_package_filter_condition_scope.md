# META
~~~ini
description=A package-level filter condition is owned by its package (an ElementFilterMembership of the package), so the names in it resolve in the package and see a metadata definition declared beside the filter.
specification=OMG KerML 1.0 (formal/26-03-01), 8.3.4.13 ElementFilterMembership; 8.2.3.5.2 Local and Global Namespaces
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=Local name resolution for an expression owned by a package
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Local {
    metadata def Marked {
        attribute on : ScalarValues::Boolean;
    }
    filter @Marked and (as Marked).on;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_package_filter_condition_scope.md"
    (diagnostics
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_package_filter_condition_scope.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:afd900a81cf69bfb4e83d9b432719f25d746cf6b88a365e21e14ab399ab8e116") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (filterMetadataTest (reference "Marked")) (memberAccessOperand (reference "on")) (typeCheckTarget (reference "Marked")))))
    (declaration (id (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ScalarValues::Boolean")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Marked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "on")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on")))))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind typeCheckTarget) (ordinal 0))
      (authored-target "Marked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
  )
  (relationships
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind typeCheckTarget) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked"))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (form package-import) (state unsupported) (start 4 11) (end 4 37))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on")))
      (featured-by (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_package_filter_condition_scope.md") (range (start 4 12) (end 4 18)) (probe (position 4 12))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind filterMetadataTest) (ordinal 0) (authored-target "Marked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))))
    )
  )
  (query (document "memory://snapshot/sysml_package_filter_condition_scope.md") (range (start 4 23) (end 4 37)) (probe (position 4 23))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind memberAccessOperand) (ordinal 0) (authored-target "on")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on")))))
    )
  )
  (query (document "memory://snapshot/sysml_package_filter_condition_scope.md") (range (start 4 27) (end 4 33)) (probe (position 4 27))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local"))) (kind typeCheckTarget) (ordinal 0) (authored-target "Marked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked")))))
    )
  )
  (query (document "memory://snapshot/sysml_package_filter_condition_scope.md") (range (start 2 23) (end 2 44)) (probe (position 2 23))
    (reference (id (source (node (document "memory://snapshot/sysml_package_filter_condition_scope.md") (qualified-name "Local::Marked::on"))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
)
~~~
