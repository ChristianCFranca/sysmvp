# META
~~~ini
description=A succession that contradicts the others is reported and left out of the order
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_contradiction.md
viewQualifiedName=TrainDoors::departureView
~~~
# SOURCE
~~~sysml
package TrainDoors {
    private import StandardViewDefinitions::*;

    part def Driver;
    part def TrainControl;
    part def DoorUnit;
    item def DepartureRequest;
    item def CloseCommand;
    item def DoorsClosed;
    item def TractionRelease;

    occurrence def Departure {
        ref part driver : Driver {
            event occurrence departureAsked;
            then event occurrence tractionAllowed;
        }
        ref part control : TrainControl {
            event occurrence requestTaken;
            then event occurrence tractionReleased;
            then event occurrence closeOrdered;
            then event occurrence closedNoted;
            first closedNoted then tractionReleased;
        }
        ref part doors : DoorUnit {
            event occurrence closeStarted;
            then event occurrence closeFinished;
        }
        message request of DepartureRequest
            from driver.departureAsked to control.requestTaken;
        message close of CloseCommand
            from control.closeOrdered to doors.closeStarted;
        message closed of DoorsClosed
            from doors.closeFinished to control.closedNoted;
        message release of TractionRelease
            from control.tractionReleased to driver.tractionAllowed;
    }

    view departureView : SequenceView {
        expose Departure;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_contradiction.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:441fea403e6653107fa3dbc698274fbfb62b27d5b84ff1836a8b4e25c58df5e4") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "control::closeOrdered")) (flowTarget (reference "doors::closeStarted")) (flowPayloadType (reference "CloseCommand")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "doors::closeFinished")) (flowTarget (reference "control::closedNoted")) (flowPayloadType (reference "DoorsClosed")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "TrainControl")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "closedNoted")) (succession (reference "tractionReleased")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "DoorUnit")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Driver")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "control::tractionReleased")) (flowTarget (reference "driver::tractionAllowed")) (flowPayloadType (reference "TractionRelease")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "driver::departureAsked")) (flowTarget (reference "control::requestTaken")) (flowPayloadType (reference "DepartureRequest")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Departure")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowSource) (ordinal 0))
      (authored-target "control::closeOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowTarget) (ordinal 0))
      (authored-target "doors::closeStarted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "CloseCommand")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowSource) (ordinal 0))
      (authored-target "doors::closeFinished")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowTarget) (ordinal 0))
      (authored-target "control::closedNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "DoorsClosed")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (kind featureTyping) (ordinal 0))
      (authored-target "TrainControl")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "closedNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "tractionReleased")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (kind featureTyping) (ordinal 0))
      (authored-target "DoorUnit")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (kind featureTyping) (ordinal 0))
      (authored-target "Driver")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowSource) (ordinal 0))
      (authored-target "control::tractionReleased")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowTarget) (ordinal 0))
      (authored-target "driver::tractionAllowed")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "TractionRelease")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowSource) (ordinal 0))
      (authored-target "driver::departureAsked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowTarget) (ordinal 0))
      (authored-target "control::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "DepartureRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Departure")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "close")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "closed")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
      (type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
      (type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
      (type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed")))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "release")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 30 17) (end 30 37)) (probe (position 30 17))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowSource) (ordinal 0) (authored-target "control::closeOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closeOrdered")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 30 41) (end 30 59)) (probe (position 30 41))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowTarget) (ordinal 0) (authored-target "doors::closeStarted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeStarted")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 29 25) (end 29 37)) (probe (position 29 25))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::close"))) (kind flowPayloadType) (ordinal 0) (authored-target "CloseCommand")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::CloseCommand")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 32 17) (end 32 36)) (probe (position 32 17))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowSource) (ordinal 0) (authored-target "doors::closeFinished")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors::closeFinished")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 32 40) (end 32 59)) (probe (position 32 40))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowTarget) (ordinal 0) (authored-target "control::closedNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 31 26) (end 31 37)) (probe (position 31 26))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::closed"))) (kind flowPayloadType) (ordinal 0) (authored-target "DoorsClosed")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorsClosed")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 16 27) (end 16 39)) (probe (position 16 27))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control"))) (kind featureTyping) (ordinal 0) (authored-target "TrainControl")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TrainControl")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 21 18) (end 21 29)) (probe (position 21 18))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "closedNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::closedNoted")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 21 35) (end 21 51)) (probe (position 21 35))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind occurrence-def) (name "Departure")) (named (kind part) (name "control")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "tractionReleased")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 23 25) (end 23 33)) (probe (position 23 25))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::doors"))) (kind featureTyping) (ordinal 0) (authored-target "DoorUnit")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DoorUnit")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 12 26) (end 12 32)) (probe (position 12 26))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver"))) (kind featureTyping) (ordinal 0) (authored-target "Driver")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Driver")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 34 17) (end 34 41)) (probe (position 34 17))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowSource) (ordinal 0) (authored-target "control::tractionReleased")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::tractionReleased")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 34 45) (end 34 67)) (probe (position 34 45))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowTarget) (ordinal 0) (authored-target "driver::tractionAllowed")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::tractionAllowed")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 33 27) (end 33 42)) (probe (position 33 27))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::release"))) (kind flowPayloadType) (ordinal 0) (authored-target "TractionRelease")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::TractionRelease")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 28 17) (end 28 38)) (probe (position 28 17))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowSource) (ordinal 0) (authored-target "driver::departureAsked")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::driver::departureAsked")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 28 42) (end 28 62)) (probe (position 28 42))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowTarget) (ordinal 0) (authored-target "control::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::control::requestTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 27 27) (end 27 43)) (probe (position 27 27))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure::request"))) (kind flowPayloadType) (ordinal 0) (authored-target "DepartureRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::DepartureRequest")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 37 25) (end 37 37)) (probe (position 37 25))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::departureView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_contradiction.md") (range (start 38 15) (end 38 24)) (probe (position 38 15))
    (reference (id (source (node (document "memory://snapshot/sequence_contradiction.md") (path (named (kind package) (name "TrainDoors")) (named (kind view) (name "departureView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Departure")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_contradiction.md") (qualified-name "TrainDoors::Departure")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:225dbf1c6b753f8dac9d5d0de53fa36296f6cd33776e1c3686271d60b1b69c4b",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_contradiction.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        11,
        19,
        11,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        17,
        12,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        26,
        12,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        29,
        13,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        34,
        14,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        17,
        16,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        27,
        16,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        29,
        17,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        34,
        18,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        34,
        19,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        34,
        20,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        12,
        21,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        18,
        21,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        35,
        21,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        17,
        23,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        25,
        23,
        33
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
        34,
        25,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        16,
        27,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        27,
        27,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        17,
        28,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        42,
        28,
        62
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        16,
        29,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        25,
        29,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        17,
        30,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        41,
        30,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        16,
        31,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        26,
        31,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        17,
        32,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        40,
        32,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        16,
        33,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        27,
        33,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        17,
        34,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        45,
        34,
        67
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        9,
        37,
        22
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::CloseCommand"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::close"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::close::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::closed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::closed::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control::closeOrdered"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control::closedNoted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control::requestTaken"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::control::tractionReleased"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::doors"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::doors::closeFinished"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::doors::closeStarted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::driver"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::driver::departureAsked"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::driver::tractionAllowed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::release"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::release::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::request"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Departure::request::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::DepartureRequest"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::DoorUnit"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::DoorsClosed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::Driver"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::TractionRelease"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::TrainControl"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TrainDoors::departureView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::close",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::close",
      "source": 25,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::close::",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::close::",
      "source": 25,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::closed",
      "source": 28,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::closed",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::closed::",
      "source": 28,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::closed::",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "TrainDoors::Departure::control",
      "source": 11,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::release",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::release",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::release::",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::release::",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::request",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TrainDoors::Departure::request",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::request::",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TrainDoors::Departure::request::",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flowPayloadType",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowSource",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "flowTarget",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "flowPayloadType",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "flowSource",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "flowTarget",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 85,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 89,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 90,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "succession",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "succession",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "succession",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "flow",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "succession",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "flow",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "succession",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "typing",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "flow",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "succession",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 51,
      "relationshipKind": "flowPayloadType",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 52,
      "relationshipKind": "flowSource",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 53,
      "relationshipKind": "flowTarget",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 68,
      "relationshipKind": "flowPayloadType",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 69,
      "relationshipKind": "flowSource",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 70,
      "relationshipKind": "flowTarget",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 21
    }
  ],
  "selectedView": {
    "reference": 28,
    "kind": "sequence-view",
    "name": "departureView",
    "source": 34
  },
  "completeness": {
    "status": "incomplete",
    "reasons": [
      {
        "code": "sequence-ordering-cycle",
        "elements": [
          31,
          29,
          28
        ]
      }
    ]
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 1,
        "provenance": "authored",
        "reference": 46,
        "source": 0,
        "target": 1
      },
      {
        "kind": "flow",
        "navigation": 23,
        "origin": 1,
        "provenance": "implied",
        "reference": 75,
        "source": 29,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 2,
        "provenance": "authored",
        "reference": 53,
        "source": 1,
        "target": 2
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 3,
        "provenance": "authored",
        "reference": 58,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 4,
        "provenance": "authored",
        "reference": 54,
        "source": 1,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 5,
        "provenance": "authored",
        "reference": 59,
        "source": 4,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 21,
        "provenance": "authored",
        "reference": 47,
        "source": 0,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 16,
        "origin": 22,
        "provenance": "authored",
        "reference": 81,
        "source": 21,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 23,
        "provenance": "authored",
        "reference": 82,
        "source": 21,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 17,
        "origin": 23,
        "provenance": "authored",
        "reference": 85,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 6,
        "provenance": "authored",
        "reference": 48,
        "source": 0,
        "target": 6
      },
      {
        "kind": "flow",
        "navigation": 27,
        "origin": 6,
        "provenance": "implied",
        "reference": 84,
        "source": 23,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 7,
        "provenance": "authored",
        "reference": 60,
        "source": 6,
        "target": 7
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 8,
        "provenance": "authored",
        "reference": 65,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 9,
        "provenance": "authored",
        "reference": 61,
        "source": 6,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 10,
        "provenance": "authored",
        "reference": 66,
        "source": 9,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 24,
        "provenance": "authored",
        "reference": 49,
        "source": 0,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 25,
        "provenance": "authored",
        "reference": 86,
        "source": 24,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 26,
        "provenance": "authored",
        "reference": 87,
        "source": 24,
        "target": 26
      },
      {
        "kind": "succession",
        "navigation": 4,
        "origin": 26,
        "provenance": "authored",
        "reference": 90,
        "source": 25,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 11,
        "provenance": "authored",
        "reference": 50,
        "source": 0,
        "target": 11
      },
      {
        "kind": "flow",
        "navigation": 31,
        "origin": 11,
        "provenance": "implied",
        "reference": 79,
        "source": 31,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 12,
        "provenance": "authored",
        "reference": 91,
        "source": 11,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 13,
        "provenance": "authored",
        "reference": 96,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 14,
        "provenance": "authored",
        "reference": 92,
        "source": 11,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 15,
        "provenance": "authored",
        "reference": 97,
        "source": 14,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 16,
        "provenance": "authored",
        "reference": 51,
        "source": 0,
        "target": 16
      },
      {
        "kind": "flow",
        "navigation": 19,
        "origin": 16,
        "provenance": "implied",
        "reference": 89,
        "source": 25,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 17,
        "provenance": "authored",
        "reference": 98,
        "source": 16,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 18,
        "provenance": "authored",
        "reference": 103,
        "source": 17,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 19,
        "provenance": "authored",
        "reference": 99,
        "source": 16,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 20,
        "provenance": "authored",
        "reference": 104,
        "source": 19,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 27,
        "provenance": "authored",
        "reference": 52,
        "source": 0,
        "target": 27
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 32,
        "provenance": "authored",
        "reference": 67,
        "source": 27,
        "target": 32
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 32,
        "provenance": "implied",
        "reference": 77,
        "source": 28,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 28,
        "provenance": "authored",
        "reference": 68,
        "source": 27,
        "target": 28
      },
      {
        "kind": "succession",
        "navigation": 10,
        "origin": 28,
        "provenance": "authored",
        "reference": 76,
        "source": 29,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 29,
        "provenance": "authored",
        "reference": 69,
        "source": 27,
        "target": 29
      },
      {
        "kind": "succession",
        "navigation": 9,
        "origin": 29,
        "provenance": "authored",
        "reference": 80,
        "source": 31,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 30,
        "provenance": "authored",
        "reference": 70,
        "source": 27,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 31,
        "provenance": "authored",
        "reference": 71,
        "source": 27,
        "target": 31
      },
      {
        "kind": "succession",
        "navigation": 8,
        "origin": 31,
        "provenance": "authored",
        "reference": 78,
        "source": 30,
        "target": 31
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        16,
        1,
        6,
        11
      ],
      "participants": [
        24,
        27,
        21
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              24,
              27,
              21
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              16,
              1,
              6,
              11
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceDefinition",
        "multiplicity": null,
        "name": "Departure",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:84f8556a8c997400be6d7bef10450ac4562356901f0a2004bb7a64c464df6fb5",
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
              2,
              4
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "close",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:622ee41e4191c4ca9787528e2470606cd3666538cf9c75cecdfaa07ab8864feb",
        "reference": 2,
        "source": 22,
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
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 1,
        "presentationKey": "p:833ed1999df4289867c89b4ff362d03a89bbada22b4019e760a9c58e841b9614",
        "reference": 29,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 2,
        "presentationKey": "p:cc2ad342b0c2b230c87b3d3daefc786676db95df2d2bb27e66df7f58b06191c6",
        "reference": 31,
        "source": 24,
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
              5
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
        "owner": 1,
        "presentationKey": "p:697cfab2bda3b1cd4b0496a74ef6fa0ac4f33cb307468e0c4689586c0b3d9616",
        "reference": 30,
        "source": 25,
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
        "owner": 4,
        "presentationKey": "p:2ff9bc7f552804452c028e50198ef412be8a3cc51f95c5638b14cd0168e538d6",
        "reference": 32,
        "source": 25,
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
        "name": "closed",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:3236a1b18c5481ef9def03d019d7da5864bcaa9218b8d33329cc7fedd3913c4d",
        "reference": 4,
        "source": 26,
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
        "presentationKey": "p:3146bd5073154948fe06208ffcb278590e5a62851e24fe2cb5601308f41851fc",
        "reference": 33,
        "source": 28,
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
        "presentationKey": "p:4711167566e14f93579c080214a4f10328a3ab1680575b6c7f7258132761de5e",
        "reference": 35,
        "source": 28,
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
        "presentationKey": "p:882f3775c45adb4a7d9f245138eb999136ff162288567c30e1644afa1fb45701",
        "reference": 34,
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
        "owner": 9,
        "presentationKey": "p:de0f694f797bd0919a633ec78431c564c51df566b0cf1f0304808eb40db3718b",
        "reference": 36,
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
        "name": "release",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:78aefbbea0f83a1630d66a80042fba63466500276e7fe7144fa42c03b9041c45",
        "reference": 18,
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
        "presentationKey": "p:e3b05cd5e59af5302537740518194a5584dcdc7e1e45a43d069d4c7bd1beb958",
        "reference": 38,
        "source": 32,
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
        "presentationKey": "p:fb02804b8a700d3c47fd567ec1719e3abfbe796ac8be5ea213a71f28ee4cdbac",
        "reference": 40,
        "source": 32,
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
        "presentationKey": "p:8c91d63f0b4b5a5e64639afa12fd856f0d2167d99d00e536985865ed87e5055e",
        "reference": 39,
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
        "owner": 14,
        "presentationKey": "p:486310868c27842e5647410d5f41c4fcb3543264ff069b6362280046b4254ba9",
        "reference": 41,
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
              17,
              19
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "request",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:57d6dd965dd88e5daad7bc8d8bbf0d3685c99d7689a48349665832e5bc469ae9",
        "reference": 20,
        "source": 18,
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
              18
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
        "owner": 16,
        "presentationKey": "p:9fc41e9d664c23b806e9c0d09c0c1043dad0804d24b9279deab5de1240582e26",
        "reference": 42,
        "source": 20,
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
        "owner": 17,
        "presentationKey": "p:a2dacec0f04d4d3ba08dfbdbe50da481a7b5672ecc796988f853699c94560a6c",
        "reference": 44,
        "source": 20,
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
              20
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
        "owner": 16,
        "presentationKey": "p:05d804955d2005d78154b3b9431046969a43c49205f2ffe87d1e2bcc69ec2ec7",
        "reference": 43,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 19,
        "presentationKey": "p:2387eca5bbbfad7689b99592643aaa7f15588e365c29af04698b6163c0ea32ab",
        "reference": 45,
        "source": 21,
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
              22,
              23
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
        "name": "doors",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:2daf173c5bf7e8f044420868694071c44e24e9f13e376a3a8cfb1a1df5937dcf",
        "reference": 12,
        "source": 14,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "DoorUnit",
              "reference": 23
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
        "name": "closeStarted",
        "notationRole": "usage",
        "owner": 21,
        "presentationKey": "p:61082a6b99d970ba9bc2af86e127773b7f6df1132ec13cf0d8ac80c1596ee4d4",
        "reference": 14,
        "source": 16,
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
        "name": "closeFinished",
        "notationRole": "usage",
        "owner": 21,
        "presentationKey": "p:be45c44dd4db69bc53be9234213a6d3ae61be4698262aa8fb6caa2233b11f69e",
        "reference": 13,
        "source": 17,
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
              25,
              26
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
        "name": "driver",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:32f6639493e96b94f956addd30c8c3cfa839af38fc5745181314d8f7d4e9ef5c",
        "reference": 15,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Driver",
              "reference": 25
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
        "name": "departureAsked",
        "notationRole": "usage",
        "owner": 24,
        "presentationKey": "p:ca6eb306814b546443869ce7d803e8ba304302f8004da6eed327e91b7096e055",
        "reference": 16,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "tractionAllowed",
        "notationRole": "usage",
        "owner": 24,
        "presentationKey": "p:ce6f55354c1d5acbf2490bfe23c3b2dabad782e81c8453f6e713e476b1661b7b",
        "reference": 17,
        "source": 4,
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
              30,
              31,
              29,
              28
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
        "name": "control",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:fbb84eb61858fe3945e3cde79f95068fbc2bce803d3b93b97f45914f7510e38d",
        "reference": 6,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "TrainControl",
              "reference": 27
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
        "name": "closedNoted",
        "notationRole": "usage",
        "owner": 27,
        "presentationKey": "p:1983d8a9fa9b0ec09cf2d88e9f28ea65a9dcec4ea80877b2da1fa06cb65586a0",
        "reference": 9,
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
        "name": "closeOrdered",
        "notationRole": "usage",
        "owner": 27,
        "presentationKey": "p:6e9b0cf548f119a680d10d559a954cfabfd11656293e129d8688dd9c4123ed1f",
        "reference": 8,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "requestTaken",
        "notationRole": "usage",
        "owner": 27,
        "presentationKey": "p:a5fe3cd9dbaafbaa41c03b60d9f0c5cc88381b413bc843bc20a417289d5c776a",
        "reference": 10,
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
        "name": "tractionReleased",
        "notationRole": "usage",
        "owner": 27,
        "presentationKey": "p:8df6f4edfeccafc54ee1de44657b7666899b7add3dfd6abd7b58a7e95fe8ea31",
        "reference": 11,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 27,
        "presentationKey": "p:8c2fd8f48145637e174101f33301471a7aacfcb8221b90f7242ddf31ddd4ca18",
        "reference": 37,
        "source": 11,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "flowPayloadType",
        "navigation": 23,
        "provenance": "authored",
        "reference": 55,
        "source": 1,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 24,
        "provenance": "authored",
        "reference": 56,
        "source": 1,
        "target": {
          "node": 29,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 25,
        "provenance": "authored",
        "reference": 57,
        "source": 1,
        "target": {
          "node": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 15,
        "provenance": "authored",
        "reference": 83,
        "source": 21,
        "target": {
          "reference": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 27,
        "provenance": "authored",
        "reference": 62,
        "source": 6,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 28,
        "provenance": "authored",
        "reference": 63,
        "source": 6,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 29,
        "provenance": "authored",
        "reference": 64,
        "source": 6,
        "target": {
          "node": 28,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 2,
        "provenance": "authored",
        "reference": 88,
        "source": 24,
        "target": {
          "reference": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 31,
        "provenance": "authored",
        "reference": 93,
        "source": 11,
        "target": {
          "reference": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 32,
        "provenance": "authored",
        "reference": 94,
        "source": 11,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 33,
        "provenance": "authored",
        "reference": 95,
        "source": 11,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 19,
        "provenance": "authored",
        "reference": 100,
        "source": 16,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 20,
        "provenance": "authored",
        "reference": 101,
        "source": 16,
        "target": {
          "node": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 21,
        "provenance": "authored",
        "reference": 102,
        "source": 16,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 6,
        "provenance": "authored",
        "reference": 72,
        "source": 27,
        "target": {
          "reference": 27,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 12,
        "provenance": "authored",
        "reference": 73,
        "source": 32,
        "target": {
          "node": 28,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 13,
        "provenance": "authored",
        "reference": 74,
        "source": 32,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "contradictions": [
        {
          "closing": {
            "kind": "succession",
            "succession": 4
          },
          "events": [
            6,
            2,
            5
          ]
        }
      ],
      "events": [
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
          "node": 30
        },
        {
          "follows": [
            6
          ],
          "lifeline": 1,
          "node": 29
        },
        {
          "follows": [
            2
          ],
          "lifeline": 2,
          "node": 22
        },
        {
          "follows": [
            3
          ],
          "lifeline": 2,
          "node": 23
        },
        {
          "follows": [
            4
          ],
          "lifeline": 1,
          "node": 28
        },
        {
          "follows": [
            1
          ],
          "lifeline": 1,
          "node": 31
        },
        {
          "follows": [
            6
          ],
          "lifeline": 0,
          "node": 26
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 24,
          "owner": null
        },
        {
          "head": "part",
          "node": 27,
          "owner": null
        },
        {
          "head": "part",
          "node": 21,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "request",
          "navigation": 18,
          "node": 16,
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
          "label": "close",
          "navigation": 22,
          "node": 1,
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
        },
        {
          "label": "closed",
          "navigation": 26,
          "node": 6,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 4,
            "status": "resolved"
          },
          "target": {
            "event": 5,
            "status": "resolved"
          }
        },
        {
          "label": "release",
          "navigation": 30,
          "node": 11,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 6,
            "status": "resolved"
          },
          "target": {
            "event": 7,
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
            6,
            7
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
            4,
            5
          ],
          "phase": null
        }
      ],
      "successions": [
        {
          "navigation": 4,
          "source": 0,
          "target": 7
        },
        {
          "navigation": 8,
          "source": 1,
          "target": 6
        },
        {
          "navigation": 9,
          "source": 6,
          "target": 2
        },
        {
          "navigation": 10,
          "source": 2,
          "target": 5
        },
        {
          "navigation": 12,
          "source": 5,
          "target": 6
        },
        {
          "navigation": 17,
          "source": 3,
          "target": 4
        }
      ]
    }
  }
}

~~~
