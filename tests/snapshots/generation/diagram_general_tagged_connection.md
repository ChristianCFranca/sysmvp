# META
~~~ini
description=A general view brings in the connections declared with a prefix keyword whose ends it shows: an edge between two ends, or an edge from the connection to each of three; a connection without a keyword stays out unless exposed
type=generate
libraries=standard
plugin=native:diagram
viewKind=general-view
viewDocument=diagram_general_tagged_connection.md
viewQualifiedName=Kettle::conflicts
~~~
# SOURCE
~~~sysml
package Kettle {
    private import StandardViewDefinitions::*;
    metadata def <conflict> ConflictMarker {
        :> annotatedElement : SysML::ConnectionUsage;
    }
    package Concerns {
        concern fastBoiling;
        concern childSafety;
        concern lowPrice;
        concern quietMorning {
            doc /* The kettle does not wake the house. */
        }
    }
    package Conflicts {
        #conflict connection <'C-01'> threeWay
            connect (Concerns::fastBoiling, Concerns::childSafety, Concerns::lowPrice) {
            doc /* A hotter surface needs insulation, which costs money. */
        }
        #conflict connection twoWay connect Concerns::fastBoiling to Concerns::quietMorning;
        connection plain connect Concerns::lowPrice to Concerns::quietMorning;
    }
    view conflicts : GeneralView {
        expose Concerns::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_general_tagged_connection.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:816e886f6382962e4b1afb375efbcc4b1a25ca1fd26c6ef416fdd74d9eebf173") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "quietMorning")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The kettle does not wake the house. "))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker"))) (kind metadata-def) (membership (kind owning) (visibility default)) (facts (short-name "conflict")))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SysML::ConnectionUsage")) (subsetting (reference "annotatedElement")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "Concerns::lowPrice")) (connectorEnd (reference "Concerns::quietMorning")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connection) (membership (kind feature) (visibility default)) (facts (short-name "C-01")) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "Concerns::fastBoiling")) (connectorEnd (reference "Concerns::childSafety")) (connectorEnd (reference "Concerns::lowPrice")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "conflict")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A hotter surface needs insulation, which costs money. "))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "Concerns::fastBoiling")) (connectorEnd (reference "Concerns::quietMorning")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "conflict")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Concerns")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "SysML::ConnectionUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "annotatedElement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 0))
      (authored-target "Concerns::lowPrice")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 1))
      (authored-target "Concerns::quietMorning")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 0))
      (authored-target "Concerns::fastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 1))
      (authored-target "Concerns::childSafety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 2))
      (authored-target "Concerns::lowPrice")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 0))
      (authored-target "Concerns::fastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 1))
      (authored-target "Concerns::quietMorning")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 1)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 1)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 2)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 1)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))
      (type (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement"))))
      (effective-type (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Core::Feature")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Core::Type")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Kernel::Connector")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Namespace")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Relationship")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectorAsUsage")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ItemUsage")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::OccurrenceUsage")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::PartUsage")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::Usage")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts")))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
  (annotation (element (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
)
~~~
# CONNECTIONS
~~~sexpr
(connections
  (connector (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))))) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))))))
  (connector (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))))) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety"))))) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice"))))))
  (connector (id (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling"))))) (end bare (feature (resolved (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning"))))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 3 30) (end 3 52)) (probe (position 3 30))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "SysML::ConnectionUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConnectionUsage")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 3 11) (end 3 27)) (probe (position 3 11))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind metadata-def) (name "ConflictMarker")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "annotatedElement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject::annotatedElement")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 19 33) (end 19 51)) (probe (position 19 33))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 0) (authored-target "Concerns::lowPrice")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 19 55) (end 19 77)) (probe (position 19 55))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::plain"))) (kind connectorEnd) (ordinal 1) (authored-target "Concerns::quietMorning")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 15 21) (end 15 42)) (probe (position 15 21))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 0) (authored-target "Concerns::fastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 15 44) (end 15 65)) (probe (position 15 44))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 1) (authored-target "Concerns::childSafety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::childSafety")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 15 67) (end 15 85)) (probe (position 15 67))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::threeWay"))) (kind connectorEnd) (ordinal 2) (authored-target "Concerns::lowPrice")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::lowPrice")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 14 9) (end 14 17)) (probe (position 14 9))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "threeWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 18 44) (end 18 65)) (probe (position 18 44))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 0) (authored-target "Concerns::fastBoiling")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::fastBoiling")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 18 69) (end 18 91)) (probe (position 18 69))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Conflicts::twoWay"))) (kind connectorEnd) (ordinal 1) (authored-target "Concerns::quietMorning")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns::quietMorning")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 18 9) (end 18 17)) (probe (position 18 9))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Conflicts")) (named (kind connection) (name "twoWay")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "conflict")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::ConflictMarker")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 21 21) (end 21 32)) (probe (position 21 21))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::conflicts"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_tagged_connection.md") (range (start 22 15) (end 22 26)) (probe (position 22 15))
    (reference (id (source (node (document "memory://snapshot/diagram_general_tagged_connection.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "conflicts")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_tagged_connection.md") (qualified-name "Kettle::Concerns")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:1bd6b53b317994fef660de084f466333fdbfb13ae41af26c0dc533c5bf24f158",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_general_tagged_connection.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        6,
        16,
        6,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        16,
        7,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        16,
        8,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        16,
        9,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        12,
        10,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        8,
        14,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        9,
        14,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        38,
        14,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        21,
        15,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        44,
        15,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        67,
        15,
        85
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        8,
        18,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        9,
        18,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        29,
        18,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        44,
        18,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        69,
        18,
        91
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        9,
        21,
        18
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::childSafety"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::fastBoiling"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::lowPrice"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::quietMorning"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::ConflictMarker"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Conflicts::threeWay"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Conflicts::threeWay::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Conflicts::twoWay"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Conflicts::twoWay::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::conflicts"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "Kettle::Concerns::quietMorning",
      "source": 4,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "MetadataUsage",
      "ownerQualifiedName": "Kettle::Conflicts::threeWay",
      "source": 5,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "MetadataUsage",
      "ownerQualifiedName": "Kettle::Conflicts::twoWay",
      "source": 11,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "connection",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "connectorEnd",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "metadataAnnotation",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "connectorEnd",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "connectorEnd",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "metadataAnnotation",
      "source": 8
    }
  ],
  "selectedView": {
    "reference": 9,
    "kind": "general-view",
    "name": "conflicts",
    "source": 16
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "connector",
        "navigation": 13,
        "origin": 5,
        "provenance": "authored",
        "reference": 13,
        "source": 1,
        "target": 2
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 6,
        "provenance": "authored",
        "reference": 25,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 3,
        "provenance": "authored",
        "reference": 14,
        "source": 2,
        "target": 3
      },
      {
        "kind": "connectorEnd",
        "navigation": 7,
        "origin": 7,
        "provenance": "authored",
        "reference": 15,
        "source": 7,
        "target": 1
      },
      {
        "kind": "connectorEnd",
        "navigation": 7,
        "origin": 7,
        "provenance": "authored",
        "reference": 16,
        "source": 7,
        "target": 0
      },
      {
        "kind": "connectorEnd",
        "navigation": 7,
        "origin": 7,
        "provenance": "authored",
        "reference": 17,
        "source": 7,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 8,
        "provenance": "authored",
        "reference": 21,
        "source": 7,
        "target": 8
      }
    ],
    "exposedRoots": [
      0,
      1,
      2,
      4
    ],
    "kind": "general-view",
    "metadata": {
      "roots": [
        0,
        1,
        2,
        4
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "childSafety",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:a074590fdb52ac887d638df52e38f7d61bee63a8125ff2c145e9d914cc22d7c7",
        "reference": 0,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "fastBoiling",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:0760a9a16e05f4414735cfe4d4ec190f8b1864706f2c82236c97b83b28185dd1",
        "reference": 1,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              3
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "documentation": [
          "The kettle does not wake the house."
        ],
        "featureDirection": null,
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "quietMorning",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:f9a85da0e3a31ed6e1dfd7b3f46680cc9cdb72deb3a361ef834412b7022eb981",
        "reference": 3,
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
        "metaclass": "Documentation",
        "multiplicity": null,
        "name": null,
        "notationRole": "annotation",
        "owner": 2,
        "presentationKey": "p:60a560db27fca1f090a00bfa4cb99f8bdae106da19c401df570e6a0211697c9f",
        "reference": 10,
        "source": 4,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "lowPrice",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:c16fdaa43c52eca4b9b579b6220b15080de2b75397a6ad107620a0d0e640d18f",
        "reference": 2,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "metadata",
            "members": [
              6
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "twoWay",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:7cd17d732ecc02ff973fb55b8af0727aa9f967f69221c1c7c1e027041f528723",
        "reference": 7,
        "source": 13,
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
        "owner": 5,
        "prefixKeyword": "conflict",
        "presentationKey": "p:4a0f99596a0740c71199fbc8ee96343c8a8d7b2e56c71c1ce96fb6cb42fbb14c",
        "reference": 12,
        "source": 11,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "metadata",
            "members": [
              8
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "threeWay",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:e5b133a53b4b90cd397ac9261453839fe580dfc6ebfac91b5d792449995b23f7",
        "reference": 5,
        "shortName": "C-01",
        "source": 7,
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
        "owner": 7,
        "prefixKeyword": "conflict",
        "presentationKey": "p:4c63fa3779e0f89fbd217dafbba7772568371f7a56d2cde08175533665c9471e",
        "reference": 11,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "connectorEnd",
        "navigation": 14,
        "provenance": "authored",
        "reference": 23,
        "source": 5,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "connectorEnd",
        "navigation": 15,
        "provenance": "authored",
        "reference": 24,
        "source": 5,
        "target": {
          "node": 2,
          "status": "resolved"
        }
      },
      {
        "kind": "metadataAnnotation",
        "navigation": 12,
        "provenance": "authored",
        "reference": 26,
        "source": 6,
        "target": {
          "reference": 4,
          "status": "resolved"
        }
      },
      {
        "kind": "connectorEnd",
        "navigation": 8,
        "provenance": "authored",
        "reference": 18,
        "source": 7,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "connectorEnd",
        "navigation": 9,
        "provenance": "authored",
        "reference": 19,
        "source": 7,
        "target": {
          "node": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "connectorEnd",
        "navigation": 10,
        "provenance": "authored",
        "reference": 20,
        "source": 7,
        "target": {
          "node": 4,
          "status": "resolved"
        }
      },
      {
        "kind": "metadataAnnotation",
        "navigation": 6,
        "provenance": "authored",
        "reference": 22,
        "source": 8,
        "target": {
          "reference": 4,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "general"
    }
  }
}

~~~
