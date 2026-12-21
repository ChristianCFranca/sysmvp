# META
~~~ini
description=A view that exposes the members of a package with a `filter` sees only the imported members the filter admits (KerML 1.0 8.3.4.13 Package::importedMemberships selects by filterCondition; a NamespaceExpose exposes the visible memberships of its namespace); the package's owned members are not filtered
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
source_expectation=accepted
rule_family=derive
expectation=semantics
rule_id=sysml-2.0:8.3.26.11:deriveViewUsageExposedElement
coverage_role=secondary
libraries=standard
~~~
# SOURCE
~~~sysml
package Query {
    metadata def Open;
    package Items {
        part def Tracked { @Open; }
        part def Closed;
    }
    package OpenItems {
        public import Items::*;
        filter @Open;
        part def Local;
    }
    view openView { expose OpenItems::*; }
}
~~~
# EXPECTED SEMANTICS
~~~sexpr
(fixture-semantics
  (view-exposed-element
    (rule_id "sysml-2.0:8.3.26.11:deriveViewUsageExposedElement")
    (source "Query::openView")
    (target "Query::Items::Tracked")
    (outcome resolved))
  (view-exposed-element
    (rule_id "sysml-2.0:8.3.26.11:deriveViewUsageExposedElement")
    (source "Query::openView")
    (target "Query::Items::Closed")
    (outcome absent))
  (view-exposed-element
    (rule_id "sysml-2.0:8.3.26.11:deriveViewUsageExposedElement")
    (source "Query::openView")
    (target "Query::OpenItems::Local")
    (outcome resolved)))
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_view_expose_filtered_package.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:8d757e037a5dc0735ba2038532ea0c9216788dc2176b1c1e765242447895f81f") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Closed"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Tracked"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (featureTyping (reference "Open")) (metadataAnnotation (reference "Open")))))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (filterMetadataTest (reference "Open")))))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "OpenItems")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Items") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems::Local"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::openView"))) (kind view) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "OpenItems")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "OpenItems")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Items")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items")))))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "OpenItems")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Closed"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Tracked"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems::Local"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::openView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::openView"))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (form package-import) (state unsupported) (start 8 15) (end 8 20))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Closed")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Tracked")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0)))))
      (type (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::metaobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::metaobjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems::Local")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::openView")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::openView")))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items::Tracked"))) (form annotating-member) (definition (resolved (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_view_expose_filtered_package.md") (range (start 3 28) (end 3 32)) (probe (position 3 28))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    )
  )
  (query (document "memory://snapshot/sysml_view_expose_filtered_package.md") (range (start 3 28) (end 3 32)) (probe (position 3 28))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "Items")) (named (kind part-def) (name "Tracked")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    )
  )
  (query (document "memory://snapshot/sysml_view_expose_filtered_package.md") (range (start 8 16) (end 8 20)) (probe (position 8 16))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems"))) (kind filterMetadataTest) (ordinal 0) (authored-target "Open")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Open")))))
    )
  )
  (query (document "memory://snapshot/sysml_view_expose_filtered_package.md") (range (start 7 22) (end 7 30)) (probe (position 7 22))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind package) (name "OpenItems")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Items")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::Items")))))
    )
  )
  (query (document "memory://snapshot/sysml_view_expose_filtered_package.md") (range (start 11 27) (end 11 39)) (probe (position 11 27))
    (reference (id (source (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (path (named (kind package) (name "Query")) (named (kind view) (name "openView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "OpenItems")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_view_expose_filtered_package.md") (qualified-name "Query::OpenItems")))))
    )
  )
)
~~~
