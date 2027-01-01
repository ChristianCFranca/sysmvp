# META
~~~ini
description=`render asElementTable` gives a Grid View the table it asks for, one row for each exposed element, also when a relationship joins two of them
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_grid_element_table_related.md
viewQualifiedName=Related::table
~~~
# SOURCE
~~~sysml
package Related {
    private import StandardViewDefinitions::*;
    package Parts {
        part heater;
        part thermostat;
        part lid;
        dependency from heater to thermostat;
    }
    view table : GridView {
        expose Parts::*;
        render Views::asElementTable;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_grid_element_table_related.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:7c0b106bec779b7c47f4fddb8e0c00775b8ca1a54ad8bd541ebab04f67ec8f85") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependency) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (dependencyClient (reference "heater")) (dependencySupplier (reference "thermostat")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::lid"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Parts")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (kind rendering) (membership (kind feature) (visibility default) (role view-rendering)) (authored (membership (kind feature) (visibility default) (role view-rendering)) (relationships (subsetting (reference "Views::asElementTable")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0))
      (authored-target "heater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0))
      (authored-target "thermostat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "Views::asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Parts")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts")))))
  )
  (relationships
    (relationship (kind dependencyClient) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0)))
    (relationship (kind dependencySupplier) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::lid"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::lid")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 6 24) (end 6 30)) (probe (position 6 24))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0) (authored-target "heater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::heater")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 6 34) (end 6 44)) (probe (position 6 34))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind package) (name "Parts")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0) (authored-target "thermostat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts::thermostat")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 8 17) (end 8 25)) (probe (position 8 17))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::table"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 10 15) (end 10 36)) (probe (position 10 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "Views::asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_element_table_related.md") (range (start 9 15) (end 9 23)) (probe (position 9 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_element_table_related.md") (path (named (kind package) (name "Related")) (named (kind view) (name "table")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Parts")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_element_table_related.md") (qualified-name "Related::Parts")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:4084cab6999b8872c4ae131265a7d9018cf8275dadd6b15e67ee766bd3634f57",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_grid_element_table_related.md",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/views.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        3,
        13,
        3,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        13,
        4,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        13,
        5,
        16
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        8,
        6,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        24,
        6,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        34,
        6,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        9,
        8,
        14
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Related::Parts::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Related::Parts::heater"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Related::Parts::lid"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Related::Parts::thermostat"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Related::table"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Views::asElementTable"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Dependency",
      "ownerQualifiedName": "Related::Parts",
      "source": 3,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "dependencyClient",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "dependencySupplier",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "dependency",
      "source": 1
    }
  ],
  "selectedView": {
    "reference": 4,
    "kind": "grid-view",
    "name": "table",
    "source": 6
  },
  "rendering": {
    "kind": "element-table",
    "status": "supported",
    "target": 5
  },
  "elementTable": {
    "columns": [
      {
        "kind": "identifier"
      },
      {
        "kind": "name"
      }
    ],
    "rows": [
      {
        "reference": 1,
        "source": 0,
        "cells": [
          null,
          "heater"
        ]
      },
      {
        "reference": 3,
        "source": 1,
        "cells": [
          null,
          "thermostat"
        ]
      },
      {
        "reference": 2,
        "source": 2,
        "cells": [
          null,
          "lid"
        ]
      }
    ]
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "dependency",
        "navigation": 4,
        "origin": 0,
        "provenance": "authored",
        "reference": 9,
        "source": 3,
        "target": 1
      }
    ],
    "exposedRoots": [
      1,
      2,
      3
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [],
      "columns": [],
      "complete": false,
      "layout": "element-table",
      "rows": [
        3,
        1,
        2
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Dependency",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:58b24a61ae33cfc05a7bbfbe6bc040ac83bb277bf22aff2588de3da4e0462763",
        "reference": 6,
        "source": 3,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "thermostat",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:c0db029a7ab559f0d80ab2ea6a88a92320b570ddb2ea530b5ccdda12e940cd4a",
        "reference": 3,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "lid",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:ef5425a71d5afc39404163230b63c844b5d61f3edace5bc5e896a9504a002a21",
        "reference": 2,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "heater",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:781da11af8df2de67afcf3cfa267827da09a58ef68815373df411f311e35298f",
        "reference": 1,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "dependencyClient",
        "navigation": 4,
        "provenance": "authored",
        "reference": 7,
        "source": 0,
        "target": {
          "node": 3,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencySupplier",
        "navigation": 5,
        "provenance": "authored",
        "reference": 8,
        "source": 0,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "grid"
    }
  }
}

~~~
