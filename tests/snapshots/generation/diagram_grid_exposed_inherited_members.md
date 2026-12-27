# META
~~~ini
description=A traceability matrix whose second expose names a part definition's members gives a column to the members it inherits, so a relationship of an inherited part keeps its cell
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_grid_exposed_inherited_members.md
viewQualifiedName=Station::trace
~~~
# SOURCE
~~~sysml
package Station {
    private import StandardViewDefinitions::*;
    package Requirements {
        requirement <'R-01'> wind;
        requirement <'R-02'> report;
    }
    part def LogicalStation {
        part sensing;
        part reporting;
    }
    part def StationDesign :> LogicalStation {
        part radio :>> reporting;
        part mast;
    }
    dependency from StationDesign::sensing to Requirements::wind;
    dependency from StationDesign::radio to Requirements::report;
    view trace : GridView {
        expose Requirements::*;
        expose StationDesign::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_grid_exposed_inherited_members.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:24fd1738ba5dc450756437b0ed9f0bc9b635cf4ae81e8e030383ea15c1ddfc54") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependency) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (dependencyClient (reference "StationDesign::sensing")) (dependencySupplier (reference "Requirements::wind")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependency) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (dependencyClient (reference "StationDesign::radio")) (dependencySupplier (reference "Requirements::report")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report"))) (kind requirement) (membership (kind feature) (visibility default)) (facts (short-name "R-02")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind"))) (kind requirement) (membership (kind feature) (visibility default)) (facts (short-name "R-01")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "LogicalStation")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::mast"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "reporting")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Requirements")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "StationDesign")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0))
      (authored-target "StationDesign::sensing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencyClient) (ordinal 0))
      (authored-target "StationDesign::radio")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0))
      (authored-target "Requirements::wind")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencySupplier) (ordinal 0))
      (authored-target "Requirements::report")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (kind specialization) (ordinal 0))
      (authored-target "LogicalStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (kind redefinition) (ordinal 0))
      (authored-target "reporting")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Requirements")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "StationDesign")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")))))
  )
  (relationships
    (relationship (kind dependencyClient) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0)))
    (relationship (kind dependencyClient) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencyClient) (ordinal 0)))
    (relationship (kind dependencySupplier) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0)))
    (relationship (kind dependencySupplier) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencySupplier) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (kind specialization) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::mast"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::mast"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::mast"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting")))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")))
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
      (subtype (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing")))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")))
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
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")))
      (supertype (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::mast")))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")))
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
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio")))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 14 20) (end 14 42)) (probe (position 14 20))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0) (authored-target "StationDesign::sensing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::sensing")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 15 20) (end 15 40)) (probe (position 15 20))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencyClient) (ordinal 0) (authored-target "StationDesign::radio")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 14 46) (end 14 64)) (probe (position 14 46))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0) (authored-target "Requirements::wind")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::wind")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 15 44) (end 15 64)) (probe (position 15 44))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (anonymous (kind dependency) (ordinal 1))))) (kind dependencySupplier) (ordinal 0) (authored-target "Requirements::report")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements::report")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 10 30) (end 10 44)) (probe (position 10 30))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign"))) (kind specialization) (ordinal 0) (authored-target "LogicalStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 11 23) (end 11 32)) (probe (position 11 23))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign::radio"))) (kind redefinition) (ordinal 0) (authored-target "reporting")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::LogicalStation::reporting")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 16 17) (end 16 25)) (probe (position 16 17))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::trace"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 17 15) (end 17 30)) (probe (position 17 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Requirements")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::Requirements")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (range (start 18 15) (end 18 31)) (probe (position 18 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (path (named (kind package) (name "Station")) (named (kind view) (name "trace")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "StationDesign")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_exposed_inherited_members.md") (qualified-name "Station::StationDesign")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:9f6b39e8438cfaa8d7a33aa54a6085c0a7b59140bda30ea1ba4e1f3c9d434567",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_grid_exposed_inherited_members.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        3,
        29,
        3,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        29,
        4,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        13,
        7,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        13,
        11,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        23,
        11,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        13,
        12,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        4,
        14,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        20,
        14,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        46,
        14,
        64
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        4,
        15,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        20,
        15,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        44,
        15,
        64
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        9,
        16,
        14
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::LogicalStation::reporting"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::LogicalStation::sensing"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::Requirements::report"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::Requirements::wind"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::StationDesign::mast"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::StationDesign::radio"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Station::trace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Dependency",
      "ownerQualifiedName": "Station",
      "source": 6,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Dependency",
      "ownerQualifiedName": "Station",
      "source": 9,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "dependencyClient",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "dependencyClient",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "dependencySupplier",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "dependencySupplier",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "dependency",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "dependency",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "redefinition",
      "source": 6
    }
  ],
  "selectedView": {
    "reference": 7,
    "kind": "grid-view",
    "name": "trace",
    "source": 12
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "dependency",
        "navigation": 7,
        "origin": 0,
        "provenance": "authored",
        "reference": 14,
        "source": 6,
        "target": 2
      },
      {
        "kind": "dependency",
        "navigation": 10,
        "origin": 1,
        "provenance": "authored",
        "reference": 15,
        "source": 5,
        "target": 3
      }
    ],
    "exposedRoots": [
      2,
      3,
      4,
      5,
      6
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [
        {
          "column": 6,
          "edge": 0,
          "row": 2
        },
        {
          "column": 5,
          "edge": 1,
          "row": 3
        }
      ],
      "columns": [
        6,
        5,
        4
      ],
      "complete": true,
      "layout": "relationship-matrix",
      "rows": [
        2,
        3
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
        "presentationKey": "p:14cabe76a6a2cfb79e873239d4aba127bbc44b86b7ae554ed673b84dbd0efbe8",
        "reference": 8,
        "source": 6,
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
        "metaclass": "Dependency",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:a44ca13ee46aff8adc20e588aed4cdbcafc664864894416aa89e7e07988903d6",
        "reference": 9,
        "source": 9,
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
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "wind",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:105f13c448953a43a91a867a71ff493f9b30306da81798e0de801cc4f8636c92",
        "reference": 4,
        "shortName": "R-01",
        "source": 0,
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
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "report",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:4b8f25aad654a8909adc6efac9577429675b2310af75d94d24ffb671caead8c6",
        "reference": 3,
        "shortName": "R-02",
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
        "name": "mast",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:7c14a78c3d70db5304e8b72214798b62d7be44a221c74b4129a6082845c60659",
        "reference": 5,
        "source": 5,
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
        "name": "radio",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:804dd141c84432b50efebf6367327f72f70d8f5ac104a87d7a36b2b79830bdf6",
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
        "name": "sensing",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:eb409c4675f17903fdc1a9c98a94e677f74d3396145dc0e4c4222491acf60256",
        "reference": 2,
        "source": 2,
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
        "navigation": 7,
        "provenance": "authored",
        "reference": 10,
        "source": 0,
        "target": {
          "node": 6,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencySupplier",
        "navigation": 8,
        "provenance": "authored",
        "reference": 12,
        "source": 0,
        "target": {
          "node": 2,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencyClient",
        "navigation": 10,
        "provenance": "authored",
        "reference": 11,
        "source": 1,
        "target": {
          "node": 5,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencySupplier",
        "navigation": 11,
        "provenance": "authored",
        "reference": 13,
        "source": 1,
        "target": {
          "node": 3,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 4,
        "provenance": "authored",
        "reference": 16,
        "source": 5,
        "target": {
          "reference": 1,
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
