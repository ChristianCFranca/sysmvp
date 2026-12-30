# META
~~~ini
description=Orders that pass through occurrences without a place in the drawing, and a succession that sets none
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_order_past_undrawn.md
viewQualifiedName=LiftInspection::inspectionView
~~~
# SOURCE
~~~sysml
package LiftInspection {
    private import StandardViewDefinitions::*;

    part def Inspector;
    part def Lift;

    item def Request;
    item def Report;

    occurrence def Inspection {
        doc /* The power cut is on nobody's lifeline, and still orders what comes before it and
             * after it. So does the warm-up, a part of the life of the lift. The bell has optional
             * ends: it may ring at any time. */
        event occurrence powerCut;
        ref part inspector : Inspector {
            event occurrence requested;
            event occurrence noted;
            event occurrence bellHeard;
        }
        ref part lift : Lift {
            event occurrence doorOpened;
            timeslice warmUp {
                event occurrence motorStarted;
            }
            event occurrence levelReached;
            event occurrence reported;
            first warmUp then levelReached;
        }
        first inspector.requested then powerCut;
        first powerCut then lift.doorOpened;
        first [0..1] inspector.requested then [0..1] inspector.bellHeard;
        message start of Request from inspector.requested to lift.warmUp.motorStarted;
        message result of Report from lift.reported to inspector.noted;
    }

    view inspectionView : SequenceView {
        expose Inspection;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_order_past_undrawn.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:ded09f20cdb0554869569948eb30ced8ade10a0e560468c632c965185ceeb374") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The power cut is on nobody's lifeline, and still orders what comes before it and\nafter it. So does the warm-up, a part of the life of the lift. The bell has optional\nends: it may ring at any time. "))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "inspector::requested")) (succession (reference "powerCut")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "powerCut")) (succession (reference "lift::doorOpened")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (membership (kind feature) (visibility default)) (facts (end-multiplicity (end source) (lower 0) (upper 1)) (end-multiplicity (end target) (lower 0) (upper 1))) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "inspector::requested")) (succession (reference "inspector::bellHeard")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Inspector")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Lift")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "warmUp")) (succession (reference "levelReached")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (portion timeslice)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "lift::reported")) (flowTarget (reference "inspector::noted")) (flowPayloadType (reference "Report")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "inspector::requested")) (flowTarget (reference "lift::warmUp::motorStarted")) (flowPayloadType (reference "Request")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Inspection")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0))
      (authored-target "powerCut")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0))
      (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "powerCut")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1))
      (authored-target "lift::doorOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1))
      (authored-target "inspector::bellHeard")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (kind featureTyping) (ordinal 0))
      (authored-target "Inspector")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (kind featureTyping) (ordinal 0))
      (authored-target "Lift")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "warmUp")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "levelReached")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowSource) (ordinal 0))
      (authored-target "lift::reported")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowTarget) (ordinal 0))
      (authored-target "inspector::noted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Report")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowSource) (ordinal 0))
      (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowTarget) (ordinal 0))
      (authored-target "lift::warmUp::motorStarted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Request")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Inspection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))))
  )
  (relationships
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeSlices"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
      (type (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
      (type (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut")))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "result")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind flow) (name "start")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 28 14) (end 28 33)) (probe (position 28 14))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 29 14) (end 29 22)) (probe (position 29 14))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0) (authored-target "powerCut")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 30 21) (end 30 40)) (probe (position 30 21))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0) (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 28 39) (end 28 47)) (probe (position 28 39))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "powerCut")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::powerCut")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 29 28) (end 29 43)) (probe (position 29 28))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1) (authored-target "lift::doorOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::doorOpened")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 30 53) (end 30 72)) (probe (position 30 53))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1) (authored-target "inspector::bellHeard")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::bellHeard")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 14 29) (end 14 38)) (probe (position 14 29))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector"))) (kind featureTyping) (ordinal 0) (authored-target "Inspector")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspector")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 19 24) (end 19 28)) (probe (position 19 24))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift"))) (kind featureTyping) (ordinal 0) (authored-target "Lift")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Lift")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 26 18) (end 26 24)) (probe (position 26 18))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "warmUp")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 26 30) (end 26 42)) (probe (position 26 30))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind occurrence-def) (name "Inspection")) (named (kind part) (name "lift")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "levelReached")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::levelReached")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 32 38) (end 32 51)) (probe (position 32 38))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowSource) (ordinal 0) (authored-target "lift::reported")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::reported")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 32 55) (end 32 70)) (probe (position 32 55))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowTarget) (ordinal 0) (authored-target "inspector::noted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::noted")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 32 26) (end 32 32)) (probe (position 32 26))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::result"))) (kind flowPayloadType) (ordinal 0) (authored-target "Report")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Report")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 31 38) (end 31 57)) (probe (position 31 38))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowSource) (ordinal 0) (authored-target "inspector::requested")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::inspector::requested")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 31 61) (end 31 85)) (probe (position 31 61))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowTarget) (ordinal 0) (authored-target "lift::warmUp::motorStarted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::lift::warmUp::motorStarted")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 31 25) (end 31 32)) (probe (position 31 25))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection::start"))) (kind flowPayloadType) (ordinal 0) (authored-target "Request")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Request")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 35 26) (end 35 38)) (probe (position 35 26))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::inspectionView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_order_past_undrawn.md") (range (start 36 15) (end 36 25)) (probe (position 36 15))
    (reference (id (source (node (document "memory://snapshot/sequence_order_past_undrawn.md") (path (named (kind package) (name "LiftInspection")) (named (kind view) (name "inspectionView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Inspection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_order_past_undrawn.md") (qualified-name "LiftInspection::Inspection")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:134f79968d6e0aea5cbbeb5a8c3740a6ed1110c6a347ee4df182e3cd126ba8c2",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_order_past_undrawn.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        9,
        19,
        9,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        8,
        12,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        25,
        13,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        17,
        14,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        29,
        14,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        29,
        15,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        29,
        16,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        29,
        17,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        17,
        19,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        24,
        19,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        29,
        20,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        22,
        21,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        33,
        22,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        29,
        24,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        29,
        25,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        12,
        26,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        18,
        26,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        30,
        26,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        8,
        28,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        14,
        28,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        39,
        28,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        8,
        29,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        14,
        29,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        28,
        29,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        8,
        30,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        21,
        30,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        53,
        30,
        72
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        16,
        31,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        25,
        31,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        38,
        31,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        61,
        31,
        85
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        16,
        32,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        26,
        32,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        38,
        32,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        55,
        32,
        70
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        9,
        35,
        23
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::inspector"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::inspector::bellHeard"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::inspector::noted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::inspector::requested"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::doorOpened"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::levelReached"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::reported"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::warmUp"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::lift::warmUp::motorStarted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::powerCut"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::result"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::result::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::start"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspection::start::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Inspector"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Lift"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Report"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::Request"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LiftInspection::inspectionView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "LiftInspection::Inspection",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LiftInspection::Inspection",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LiftInspection::Inspection",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LiftInspection::Inspection",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LiftInspection::Inspection::lift",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LiftInspection::Inspection::result",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LiftInspection::Inspection::result",
      "source": 34,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LiftInspection::Inspection::result::",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LiftInspection::Inspection::result::",
      "source": 34,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LiftInspection::Inspection::start",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LiftInspection::Inspection::start",
      "source": 30,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LiftInspection::Inspection::start::",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LiftInspection::Inspection::start::",
      "source": 30,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "typing",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "flow",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "flow",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "succession",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "succession",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "flowPayloadType",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 51,
      "relationshipKind": "flowSource",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 52,
      "relationshipKind": "flowTarget",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "flowPayloadType",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "flowSource",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "flowTarget",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 17
    }
  ],
  "selectedView": {
    "reference": 22,
    "kind": "sequence-view",
    "name": "inspectionView",
    "source": 35
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 16,
        "provenance": "authored",
        "reference": 36,
        "source": 0,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 22,
        "provenance": "authored",
        "reference": 58,
        "source": 16,
        "target": 22
      },
      {
        "kind": "succession",
        "navigation": 16,
        "origin": 22,
        "provenance": "implied",
        "reference": 68,
        "source": 19,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 19,
        "provenance": "authored",
        "reference": 59,
        "source": 16,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 20,
        "provenance": "authored",
        "reference": 67,
        "source": 19,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 21,
        "provenance": "authored",
        "reference": 60,
        "source": 16,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 17,
        "provenance": "authored",
        "reference": 61,
        "source": 16,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 18,
        "provenance": "authored",
        "reference": 62,
        "source": 16,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 2,
        "provenance": "authored",
        "reference": 37,
        "source": 0,
        "target": 2
      },
      {
        "kind": "succession",
        "navigation": 19,
        "origin": 2,
        "provenance": "implied",
        "reference": 56,
        "source": 26,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 3,
        "provenance": "authored",
        "reference": 38,
        "source": 0,
        "target": 3
      },
      {
        "kind": "succession",
        "navigation": 22,
        "origin": 3,
        "provenance": "implied",
        "reference": 69,
        "source": 1,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 4,
        "provenance": "authored",
        "reference": 39,
        "source": 0,
        "target": 4
      },
      {
        "kind": "succession",
        "navigation": 25,
        "origin": 4,
        "provenance": "implied",
        "reference": 57,
        "source": 26,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 6,
        "provenance": "authored",
        "reference": 40,
        "source": 0,
        "target": 6
      },
      {
        "kind": "flow",
        "navigation": 28,
        "origin": 6,
        "provenance": "implied",
        "reference": 55,
        "source": 26,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 7,
        "provenance": "authored",
        "reference": 77,
        "source": 6,
        "target": 7
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 8,
        "provenance": "authored",
        "reference": 82,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 9,
        "provenance": "authored",
        "reference": 78,
        "source": 6,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 10,
        "provenance": "authored",
        "reference": 83,
        "source": 9,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 31,
        "origin": 11,
        "provenance": "authored",
        "reference": 41,
        "source": 0,
        "target": 11
      },
      {
        "kind": "flow",
        "navigation": 32,
        "origin": 11,
        "provenance": "implied",
        "reference": 66,
        "source": 21,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 12,
        "provenance": "authored",
        "reference": 70,
        "source": 11,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 13,
        "provenance": "authored",
        "reference": 75,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 14,
        "provenance": "authored",
        "reference": 71,
        "source": 11,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 15,
        "provenance": "authored",
        "reference": 76,
        "source": 14,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 5,
        "provenance": "authored",
        "reference": 42,
        "source": 0,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 23,
        "provenance": "authored",
        "reference": 43,
        "source": 0,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 24,
        "provenance": "authored",
        "reference": 51,
        "source": 23,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 25,
        "provenance": "authored",
        "reference": 52,
        "source": 23,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 26,
        "provenance": "authored",
        "reference": 53,
        "source": 23,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 1,
        "provenance": "authored",
        "reference": 44,
        "source": 0,
        "target": 1
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        6,
        11
      ],
      "participants": [
        23,
        16
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              23,
              16
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              6,
              11
            ],
            "provenance": "direct"
          },
          {
            "kind": "occurrences",
            "members": [
              1
            ],
            "provenance": "direct"
          },
          {
            "kind": "members",
            "members": [
              5
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceDefinition",
        "multiplicity": null,
        "name": "Inspection",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:8f0e73c6f7651c5ee36811616ead70d07e58e35d73f38ce4a23e8a65b4d167d3",
        "reference": 0,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "powerCut",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:7aca18d696e9cd06a3fccb7d314ac49efdecb3c62d54be41406922f8533f1336",
        "reference": 13,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:16f6cff436fe618cf58c42f1ee0831a325d4e9ee7ab356c0b87b920efed16589",
        "reference": 24,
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
        "direction": null,
        "featureDirection": null,
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:bf00bb393f1cc7ded731279e2d4bd3dff8264c08989977e69ac6baca292f643f",
        "reference": 25,
        "source": 21,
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
        "presentationKey": "p:e9e2c60269c6ce40ed65aa404481cea6c8889b75ec7f01baedadb9d44ee6c914",
        "reference": 26,
        "source": 24,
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
        "owner": 0,
        "presentationKey": "p:3ffe7177bb194ff92ead15daedac3ddd17b200f158008fb64884af16ac999fa0",
        "reference": 23,
        "source": 1,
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
              7,
              9
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:21aa402172c9f04cbee67163d702577b1447e7230764be829dc495a27a8c1fe9",
        "reference": 16,
        "source": 27,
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
              8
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
        "owner": 6,
        "presentationKey": "p:2ef85b9d474f76853c73c198a1ae11af8a2751a0f8645ebc6b226c3f2221ce53",
        "reference": 32,
        "source": 29,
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
        "owner": 7,
        "presentationKey": "p:0675d8c0745da4b63f4a748673a446f19a633605c453a68fad042b47af409410",
        "reference": 34,
        "source": 29,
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
        "owner": 6,
        "presentationKey": "p:23ef504cbc672a3d4c03002e25252baf6fb789e9f981459a87fcb2277ece058c",
        "reference": 33,
        "source": 30,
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
        "presentationKey": "p:5ec4061cbeb7b9f17add0fde2046c066b564acca35a885e2063dcaa4e2e9cc5a",
        "reference": 35,
        "source": 30,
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
              12,
              14
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "result",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:7e61e455f6e38d3c6b61b739550ff3847ffac8fc493126e894ce8f7afd8b7624",
        "reference": 14,
        "source": 31,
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
              13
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
        "owner": 11,
        "presentationKey": "p:8629b06efe3e6cd830ccf8520b5c37a4a477966fa646f5e8f1e364e4807dde14",
        "reference": 28,
        "source": 33,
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
        "owner": 12,
        "presentationKey": "p:1077cd72d42995735b27b59aef5277773306fea2f93ad61ab635bad8cc30a297",
        "reference": 30,
        "source": 33,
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
              15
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
        "owner": 11,
        "presentationKey": "p:b3fd5c084f9c5b7fcd8fa921943d37be9cd0e4f8b077525b69e8a953b92f9960",
        "reference": 29,
        "source": 34,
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
        "owner": 14,
        "presentationKey": "p:fe157c931b9edc3b667fd116d9bf0a36a32a120e457d866486544b89b54232e9",
        "reference": 31,
        "source": 34,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "occurrences",
            "members": [
              17,
              19,
              18,
              21
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "lift",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8da0686538c6150f1fd503bddf993028b9198cd50c9926d13f3bda94c9609954",
        "reference": 6,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Lift",
              "reference": 19
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "doorOpened",
        "notationRole": "usage",
        "owner": 16,
        "presentationKey": "p:b467a2efe6361c6a98de1b74e8cbf4c35ad9f5037d010a271e8a58e0158a6df5",
        "reference": 8,
        "source": 10,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "levelReached",
        "notationRole": "usage",
        "owner": 16,
        "presentationKey": "p:0deec860e5bbdcf3f900f31b5d8e833260175d282de8715f89f6a24af6a56704",
        "reference": 9,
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
            "kind": "occurrences",
            "members": [
              20
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "warmUp",
        "notationRole": "usage",
        "owner": 16,
        "presentationKey": "p:5b7d00322df41d83b65856c6175b1a2f14931c717204d662ebb8d441eedfd18b",
        "reference": 11,
        "source": 11,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "motorStarted",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:5238e96738625c35f8bf63329513af1243bb04f3a6310c86d5907645382c1ffe",
        "reference": 12,
        "source": 12,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "reported",
        "notationRole": "usage",
        "owner": 16,
        "presentationKey": "p:60485d8f3192147c204eaccea58e5835dfb1ce616403bbf8a8f76ce0c9b8038d",
        "reference": 10,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 16,
        "presentationKey": "p:e71b9c710e309715b8fd8059cf41bdeff69ba0fa85ce99e2aba8f8079d973cf2",
        "reference": 27,
        "source": 15,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "occurrences",
            "members": [
              26,
              24,
              25
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "inspector",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:2cf89a68b6e5bf2bbfea970306a668a6d1c4b87589c474e2342d0d99698601c5",
        "reference": 2,
        "source": 3,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Inspector",
              "reference": 18
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "noted",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:f87c2d68c0383d1aadad6c142e9283c00229e8f631af5ec5211fe06fece0ad7e",
        "reference": 4,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "bellHeard",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:2849b35443e29b66c15ec6926f8e0e22768dbef2c3c45be932150445232a0514",
        "reference": 3,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "requested",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:4ecd7f9e157b885ad4e906886fd58d22b936c098dc01a7108db7a315994bab71",
        "reference": 5,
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
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 63,
        "source": 16,
        "target": {
          "reference": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 16,
        "provenance": "authored",
        "reference": 64,
        "source": 22,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 17,
        "provenance": "authored",
        "reference": 65,
        "source": 22,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 19,
        "provenance": "authored",
        "reference": 45,
        "source": 2,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 20,
        "provenance": "authored",
        "reference": 46,
        "source": 2,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 22,
        "provenance": "authored",
        "reference": 47,
        "source": 3,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 23,
        "provenance": "authored",
        "reference": 48,
        "source": 3,
        "target": {
          "node": 17,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 25,
        "provenance": "authored",
        "reference": 49,
        "source": 4,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 26,
        "provenance": "authored",
        "reference": 50,
        "source": 4,
        "target": {
          "node": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 28,
        "provenance": "authored",
        "reference": 79,
        "source": 6,
        "target": {
          "reference": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 29,
        "provenance": "authored",
        "reference": 80,
        "source": 6,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 30,
        "provenance": "authored",
        "reference": 81,
        "source": 6,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 32,
        "provenance": "authored",
        "reference": 72,
        "source": 11,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 33,
        "provenance": "authored",
        "reference": 73,
        "source": 11,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 34,
        "provenance": "authored",
        "reference": 74,
        "source": 11,
        "target": {
          "node": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 4,
        "provenance": "authored",
        "reference": 54,
        "source": 23,
        "target": {
          "reference": 18,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "contradictions": [],
      "events": [
        {
          "follows": [],
          "lifeline": 0,
          "node": 26
        },
        {
          "follows": [
            0
          ],
          "lifeline": 1,
          "node": 20
        },
        {
          "follows": [],
          "lifeline": 1,
          "node": 21
        },
        {
          "follows": [
            2
          ],
          "lifeline": 0,
          "node": 24
        },
        {
          "follows": [],
          "lifeline": 0,
          "node": 25
        },
        {
          "follows": [
            0
          ],
          "lifeline": 1,
          "node": 17
        },
        {
          "follows": [
            1
          ],
          "lifeline": 1,
          "node": 18
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 23,
          "owner": null
        },
        {
          "head": "part",
          "node": 16,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "start",
          "navigation": 27,
          "node": 6,
          "phase": null,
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
          "label": "result",
          "navigation": 31,
          "node": 11,
          "phase": null,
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
      "phases": [],
      "rows": [
        {
          "events": [
            0,
            1
          ],
          "phase": null
        },
        {
          "events": [
            5
          ],
          "phase": null
        },
        {
          "events": [
            6
          ],
          "phase": null
        },
        {
          "events": [
            2,
            3
          ],
          "phase": null
        },
        {
          "events": [
            4
          ],
          "phase": null
        }
      ],
      "successions": []
    }
  }
}

~~~
