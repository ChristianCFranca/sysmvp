# META
~~~ini
description=A grid view whose two exposes name the same elements is a square matrix: every element on both axes, and each relationship in the row of each of its ends
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_grid_same_expose_twice.md
viewQualifiedName=Kettle::conflicts
~~~
# SOURCE
~~~sysml
package Kettle {
    private import StandardViewDefinitions::*;
    metadata def <conflict> ConflictMarker {
        :> annotatedElement : SysML::Dependency;
    }
    package Concerns {
        concern def FastBoiling;
        concern def ChildSafety;
        concern def QuietMorning;
        #conflict dependency from FastBoiling to ChildSafety;
    }
    view conflicts : GridView {
        expose Concerns::*;
        expose Concerns::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_grid_same_expose_twice.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:9a1c1a0a8ec8ca438d9148d5d0f7e1b5da75bedaf6a32f2637aca419d3e0ffe6") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependency) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (dependencyClient (reference "FastBoiling")) (dependencySupplier (reference "ChildSafety")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "conflict")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::QuietMorning"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker"))) (kind metadata-def) (membership (kind owning) (visibility default)) (facts (short-name "conflict")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SysML::Dependency")) (subsetting (reference "annotatedElement")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Concerns")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Concerns")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0))
      (authored-target "FastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0))
      (authored-target "ChildSafety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "SysML::Dependency")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "annotatedElement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns")))))
  )
  (relationships
    (relationship (kind dependencyClient) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0)))
    (relationship (kind dependencySupplier) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::QuietMorning"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::metaobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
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
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::QuietMorning")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker")))
      (type (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Relationship")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts")))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 9 34) (end 9 45)) (probe (position 9 34))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0) (authored-target "FastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::FastBoiling")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 9 49) (end 9 60)) (probe (position 9 49))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0) (authored-target "ChildSafety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns::ChildSafety")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 9 9) (end 9 17)) (probe (position 9 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::ConflictMarker")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 3 30) (end 3 47)) (probe (position 3 30))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "SysML::Dependency")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Dependency")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 3 11) (end 3 27)) (probe (position 3 11))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "annotatedElement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 11 21) (end 11 29)) (probe (position 11 21))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 12 15) (end 12 26)) (probe (position 12 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_same_expose_twice.md") (range (start 13 15) (end 13 26)) (probe (position 13 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_same_expose_twice.md") (qualified-name "Kettle::Concerns")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:cc87672f23bdb598e466c04746c2d6538b61bac2a10d612f5df7960171eaaf02",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_grid_same_expose_twice.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        6,
        20,
        6,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        20,
        7,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        20,
        8,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        8,
        9,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        9,
        9,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        18,
        9,
        61
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        34,
        9,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        49,
        9,
        60
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        9,
        11,
        18
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::ChildSafety"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::FastBoiling"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::QuietMorning"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::ConflictMarker"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::conflicts"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Dependency",
      "ownerQualifiedName": "Kettle::Concerns",
      "source": 5,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "MetadataUsage",
      "ownerQualifiedName": "Kettle::Concerns::",
      "source": 3,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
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
      "ordinal": 2,
      "relationshipKind": "metadataAnnotation",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "dependency",
      "source": 3
    }
  ],
  "selectedView": {
    "reference": 6,
    "kind": "grid-view",
    "name": "conflicts",
    "source": 8
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "dependency",
        "navigation": 6,
        "origin": 0,
        "provenance": "authored",
        "reference": 13,
        "source": 3,
        "target": 2
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 1,
        "provenance": "authored",
        "reference": 9,
        "source": 0,
        "target": 1
      }
    ],
    "exposedRoots": [
      2,
      3,
      4
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [
        {
          "column": 2,
          "edge": 0,
          "row": 3
        },
        {
          "column": 3,
          "edge": 0,
          "row": 2
        }
      ],
      "columns": [
        3,
        2,
        4
      ],
      "complete": true,
      "layout": "relationship-matrix",
      "rows": [
        3,
        2,
        4
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "metadata",
            "members": [
              1
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Dependency",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:68c74b4695cfc1205710924eb4f0107f31af7003c10dddf5da0a96b177f7497a",
        "reference": 7,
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
        "metaclass": "MetadataUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "annotation",
        "owner": 0,
        "prefixKeyword": "conflict",
        "presentationKey": "p:79f80f78bad45832db63934c0aec92f8ef1c8557a6f26135e26b895358996867",
        "reference": 8,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "ChildSafety",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:dc6ecfa015513cdac4776354195e6aa6640c1bf856dd34b8497d7280a1e43cc3",
        "reference": 2,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "FastBoiling",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:6114d5b73e3e94d7d6c569869093542d35f39c10e3473c0e3229c466ddbb2dc4",
        "reference": 3,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "QuietMorning",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:5bd08547d5d86f238d4820e7f8a9906472769a4c85109855353694097b73e965",
        "reference": 4,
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
        "navigation": 6,
        "provenance": "authored",
        "reference": 10,
        "source": 0,
        "target": {
          "node": 3,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencySupplier",
        "navigation": 7,
        "provenance": "authored",
        "reference": 11,
        "source": 0,
        "target": {
          "node": 2,
          "status": "resolved"
        }
      },
      {
        "kind": "metadataAnnotation",
        "navigation": 4,
        "provenance": "authored",
        "reference": 12,
        "source": 1,
        "target": {
          "reference": 5,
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
