# META
~~~ini
description=Phases that would each come before the other: the notice names them, since no event is in the cycle
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_phases_contradiction.md
viewQualifiedName=Ferry::crossingView
~~~
# SOURCE
~~~sysml
package Ferry {
    private import StandardViewDefinitions::*;

    part def Captain;
    part def Crew;

    item def Order;

    occurrence def Crossing {
        ref part captain : Captain;
        ref part crew : Crew;

        timeslice boarding {
            message openRamp of Order from captain to crew;
        }
        timeslice sailing {
            message castOff of Order from captain to crew;
        }
        first boarding then sailing;
        first sailing then boarding;
    }

    view crossingView : SequenceView {
        expose Crossing;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_phases_contradiction.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:066c83cb3dca5354c85b9c41f400ec08e3f322af274809e4b0c1eece5c6549d4") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "boarding")) (succession (reference "sailing")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "sailing")) (succession (reference "boarding")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (portion timeslice)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "captain")) (flowTarget (reference "crew")) (flowPayloadType (reference "Order")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Captain")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Crew")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (portion timeslice)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "captain")) (flowTarget (reference "crew")) (flowPayloadType (reference "Order")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Crossing")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "boarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0))
      (authored-target "sailing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "sailing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1))
      (authored-target "boarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowSource) (ordinal 0))
      (authored-target "captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowTarget) (ordinal 0))
      (authored-target "crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Order")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (kind featureTyping) (ordinal 0))
      (authored-target "Captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (kind featureTyping) (ordinal 0))
      (authored-target "Crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowSource) (ordinal 0))
      (authored-target "captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowTarget) (ordinal 0))
      (authored-target "crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Order")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Crossing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))))
  )
  (relationships
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceTimeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceTimeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::MessageAction")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "boarding")) (named (kind flow) (name "openRamp")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (type (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (type (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceTimeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::spaceTimeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::MessageAction")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (named (kind occurrence) (name "sailing")) (named (kind flow) (name "castOff")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 18 14) (end 18 22)) (probe (position 18 14))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "boarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 19 14) (end 19 21)) (probe (position 19 14))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0) (authored-target "sailing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 18 28) (end 18 35)) (probe (position 18 28))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "sailing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 19 27) (end 19 35)) (probe (position 19 27))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind occurrence-def) (name "Crossing")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1) (authored-target "boarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 13 43) (end 13 50)) (probe (position 13 43))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowSource) (ordinal 0) (authored-target "captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 13 54) (end 13 58)) (probe (position 13 54))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowTarget) (ordinal 0) (authored-target "crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 13 32) (end 13 37)) (probe (position 13 32))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::boarding::openRamp"))) (kind flowPayloadType) (ordinal 0) (authored-target "Order")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 9 27) (end 9 34)) (probe (position 9 27))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain"))) (kind featureTyping) (ordinal 0) (authored-target "Captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Captain")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 10 24) (end 10 28)) (probe (position 10 24))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew"))) (kind featureTyping) (ordinal 0) (authored-target "Crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crew")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 16 42) (end 16 49)) (probe (position 16 42))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowSource) (ordinal 0) (authored-target "captain")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::captain")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 16 53) (end 16 57)) (probe (position 16 53))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowTarget) (ordinal 0) (authored-target "crew")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::crew")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 16 31) (end 16 36)) (probe (position 16 31))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing::sailing::castOff"))) (kind flowPayloadType) (ordinal 0) (authored-target "Order")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Order")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 22 24) (end 22 36)) (probe (position 22 24))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::crossingView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_phases_contradiction.md") (range (start 23 15) (end 23 23)) (probe (position 23 15))
    (reference (id (source (node (document "memory://snapshot/sequence_phases_contradiction.md") (path (named (kind package) (name "Ferry")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Crossing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_phases_contradiction.md") (qualified-name "Ferry::Crossing")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:d5998671eeaa4b654c516806be56c5770bb73c983a7a5f3d68cca7252b4d6251",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_phases_contradiction.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        8,
        19,
        8,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        17,
        9,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        27,
        9,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        17,
        10,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        24,
        10,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        18,
        12,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        20,
        13,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        32,
        13,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        43,
        13,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        54,
        13,
        58
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        18,
        15,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        20,
        16,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        31,
        16,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        42,
        16,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        53,
        16,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        8,
        18,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        14,
        18,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        28,
        18,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        8,
        19,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        14,
        19,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        27,
        19,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        9,
        22,
        21
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Captain"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crew"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::boarding"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::boarding::openRamp"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::boarding::openRamp::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::captain"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::crew"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::sailing"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::sailing::castOff"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Crossing::sailing::castOff::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::Order"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Ferry::crossingView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "Ferry::Crossing",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "Ferry::Crossing",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "Ferry::Crossing::boarding::openRamp",
      "source": 8,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "Ferry::Crossing::boarding::openRamp",
      "source": 9,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "Ferry::Crossing::boarding::openRamp::",
      "source": 8,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "Ferry::Crossing::boarding::openRamp::",
      "source": 9,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "Ferry::Crossing::sailing::castOff",
      "source": 13,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "Ferry::Crossing::sailing::castOff",
      "source": 14,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "Ferry::Crossing::sailing::castOff::",
      "source": 13,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "Ferry::Crossing::sailing::castOff::",
      "source": 14,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "succession",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "flowPayloadType",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "flowSource",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "flowTarget",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "flow",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "flow",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "succession",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "containment",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "flowPayloadType",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "flowSource",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "flowTarget",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 11
    }
  ],
  "selectedView": {
    "reference": 13,
    "kind": "sequence-view",
    "name": "crossingView",
    "source": 21
  },
  "completeness": {
    "status": "incomplete",
    "reasons": [
      {
        "code": "sequence-ordering-cycle",
        "elements": [
          7,
          1
        ]
      }
    ]
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 15,
        "provenance": "authored",
        "reference": 24,
        "source": 0,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 13,
        "provenance": "authored",
        "reference": 25,
        "source": 0,
        "target": 13
      },
      {
        "kind": "succession",
        "navigation": 16,
        "origin": 13,
        "provenance": "implied",
        "reference": 35,
        "source": 7,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 14,
        "provenance": "authored",
        "reference": 26,
        "source": 0,
        "target": 14
      },
      {
        "kind": "succession",
        "navigation": 19,
        "origin": 14,
        "provenance": "implied",
        "reference": 48,
        "source": 1,
        "target": 7
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 16,
        "provenance": "authored",
        "reference": 27,
        "source": 0,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 1,
        "provenance": "authored",
        "reference": 28,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 2,
        "provenance": "authored",
        "reference": 47,
        "source": 1,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 12,
        "origin": 2,
        "provenance": "implied",
        "reference": 43,
        "source": 16,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 3,
        "provenance": "authored",
        "reference": 49,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 4,
        "provenance": "authored",
        "reference": 54,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 5,
        "provenance": "authored",
        "reference": 50,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 6,
        "provenance": "authored",
        "reference": 55,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 7,
        "provenance": "authored",
        "reference": 29,
        "source": 0,
        "target": 7
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 8,
        "provenance": "authored",
        "reference": 34,
        "source": 7,
        "target": 8
      },
      {
        "kind": "flow",
        "navigation": 7,
        "origin": 8,
        "provenance": "implied",
        "reference": 44,
        "source": 16,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 9,
        "provenance": "authored",
        "reference": 36,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 10,
        "provenance": "authored",
        "reference": 41,
        "source": 9,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 11,
        "provenance": "authored",
        "reference": 37,
        "source": 8,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 12,
        "provenance": "authored",
        "reference": 42,
        "source": 11,
        "target": 12
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        8,
        2
      ],
      "participants": [
        16,
        15
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              16,
              15
            ],
            "provenance": "direct"
          },
          {
            "kind": "occurrences",
            "members": [
              7,
              1
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceDefinition",
        "multiplicity": null,
        "name": "Crossing",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:58b8ee2a9dacf2db893d3eef27cc67bf3c7e18c098dab22f7b606b1a6e1e09d4",
        "reference": 2,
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
            "kind": "connections",
            "members": [
              2
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "sailing",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:a32193265de815280047b6fbf16416213d9e60925d0539c4814812e01930e937",
        "reference": 9,
        "source": 10,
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
              3,
              5
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "castOff",
        "notationRole": "usage",
        "owner": 1,
        "presentationKey": "p:86e3d6d907341ee6ad0f8bb9209eb2f56183e9c607250b588ae12d5fc1ecd213",
        "reference": 10,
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
            "kind": "members",
            "members": [
              4
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 2,
        "presentationKey": "p:081f1420b48f795f7bf19239eaf889c09d0008d75cb2986897b06e9bf707a08d",
        "reference": 20,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 3,
        "presentationKey": "p:29910652d73aca3f56aa9a9618de731dfd5474ef7a2e8d1f9d0e6bae31408af5",
        "reference": 22,
        "source": 13,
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
              6
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 2,
        "presentationKey": "p:a5f5a92bb35d2613fc4ab6c5851ee119e383113c6a2bf3947537176efd96d31c",
        "reference": 21,
        "source": 14,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 5,
        "presentationKey": "p:a87e93ce2c4e186614b6cd65ef44632d822d2dfb6e6b081bda284233e2533c37",
        "reference": 23,
        "source": 14,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "connections",
            "members": [
              8
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "boarding",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:88d9f33d14a2f1b8f78170a1e828745b2c2316ad9fd36d960c6aba5636427b6f",
        "reference": 4,
        "source": 5,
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
              9,
              11
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "openRamp",
        "notationRole": "usage",
        "owner": 7,
        "presentationKey": "p:9ec0d3fc60a7beb4382d1d6d91b5710f8f84a19949f9e532d0274d0b3e90ecab",
        "reference": 5,
        "source": 6,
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
              10
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 8,
        "presentationKey": "p:0ed889ff6e8b6e5db9fafa3c84bb5b9738009cdd0fa4560c084cc3a9de659873",
        "reference": 16,
        "source": 8,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 9,
        "presentationKey": "p:a3974302713ba23eb38e5e621ea30cda13a519ad3324fc0d73017209a5f64261",
        "reference": 18,
        "source": 8,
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
              12
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 8,
        "presentationKey": "p:a56ccfbbfa0a440bbbbd0f48e8db57cf6e9042eec7c0e5c0a70a14ea7df8cd10",
        "reference": 17,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 11,
        "presentationKey": "p:601d61df0423a1aed85d3d133701e0862bfbad3316f087ed1b02464ff5430bbe",
        "reference": 19,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:182f1dde6a5063eb553276b7bc613db40b5bc7d1acf0f3d7b069ce632e7b9893",
        "reference": 14,
        "source": 15,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:0308d9ce869ea45326d4629cf98f2b3191b37e14e82e724c7b83824533a6b33e",
        "reference": 15,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "crew",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:64683a54e3bb19208177da98ca77c24dc0c15ae29cfd7209a8152954f2bb774b",
        "reference": 8,
        "source": 3,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Crew",
              "reference": 1
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "captain",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:c14425f5783149d5d9c5ed0afa2da86a52855686de161799890b827df5787a49",
        "reference": 7,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Captain",
              "reference": 0
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 4,
        "provenance": "authored",
        "reference": 46,
        "source": 15,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 16,
        "provenance": "authored",
        "reference": 30,
        "source": 13,
        "target": {
          "node": 7,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 17,
        "provenance": "authored",
        "reference": 31,
        "source": 13,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 19,
        "provenance": "authored",
        "reference": 32,
        "source": 14,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 20,
        "provenance": "authored",
        "reference": 33,
        "source": 14,
        "target": {
          "node": 7,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 2,
        "provenance": "authored",
        "reference": 45,
        "source": 16,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 12,
        "provenance": "authored",
        "reference": 51,
        "source": 2,
        "target": {
          "reference": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 13,
        "provenance": "authored",
        "reference": 52,
        "source": 2,
        "target": {
          "node": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 14,
        "provenance": "authored",
        "reference": 53,
        "source": 2,
        "target": {
          "node": 15,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 7,
        "provenance": "authored",
        "reference": 38,
        "source": 8,
        "target": {
          "reference": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 8,
        "provenance": "authored",
        "reference": 39,
        "source": 8,
        "target": {
          "node": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 9,
        "provenance": "authored",
        "reference": 40,
        "source": 8,
        "target": {
          "node": 15,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "contradictions": [
        {
          "closing": {
            "kind": "phases"
          },
          "events": []
        }
      ],
      "events": [
        {
          "follows": [],
          "lifeline": 0,
          "node": null
        },
        {
          "follows": [
            0
          ],
          "lifeline": 1,
          "node": null
        },
        {
          "follows": [],
          "lifeline": 0,
          "node": null
        },
        {
          "follows": [
            2
          ],
          "lifeline": 1,
          "node": null
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 16,
          "owner": null
        },
        {
          "head": "part",
          "node": 15,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "openRamp",
          "navigation": 6,
          "node": 8,
          "phase": 0,
          "provenance": "authored",
          "source": {
            "event": 0,
            "status": "resolved"
          },
          "target": {
            "event": 1,
            "status": "resolved"
          }
        },
        {
          "label": "castOff",
          "navigation": 11,
          "node": 2,
          "phase": 1,
          "provenance": "authored",
          "source": {
            "event": 2,
            "status": "resolved"
          },
          "target": {
            "event": 3,
            "status": "resolved"
          }
        }
      ],
      "phases": [
        {
          "follows": [],
          "node": 7,
          "owner": null
        },
        {
          "follows": [
            0
          ],
          "node": 1,
          "owner": null
        }
      ],
      "rows": [
        {
          "events": [
            0,
            1
          ],
          "phase": 0
        },
        {
          "events": [
            2,
            3
          ],
          "phase": 1
        }
      ],
      "successions": []
    }
  }
}

~~~
