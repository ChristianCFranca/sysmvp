# META
~~~ini
description=Two messages cross in transit: neither can stand at one height, and the order between their ends holds
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_crossing_messages.md
viewQualifiedName=SatellitePass::crossingView
~~~
# SOURCE
~~~sysml
package SatellitePass {
    private import StandardViewDefinitions::*;

    part def FlightController;
    part def GroundStation;
    part def Satellite;
    part def Camera;

    item def ResumeImaging;
    item def TemperatureReading;
    item def OverheatAlarm;
    item def CommandRejection;

    occurrence def CommandCrossesAlarm {
        doc /* The command to resume imaging and the overheat alarm are in
             * flight at the same time, 270 ms each way. */
        ref part controller : FlightController {
            event occurrence resumeOrdered;
            then event occurrence alarmSeen;
            then event occurrence rejectionSeen;
        }
        ref part groundStation : GroundStation {
            event occurrence orderTaken;
            then event occurrence commandSent;
            then event occurrence alarmReceived;
            then event occurrence alarmShown;
            then event occurrence rejectionReceived;
            then event occurrence rejectionShown;
        }
        ref part satellite : Satellite {
            event occurrence overheatFound;
            then event occurrence alarmSent;
            perform action enterSafeMode;
            event occurrence commandReceived;
            then event occurrence commandRejected;
            first alarmSent then enterSafeMode;
            first enterSafeMode then commandReceived;
        }
        ref part camera : Camera {
            event occurrence temperatureRead;
        }
        message resumeOrder of ResumeImaging
            from controller.resumeOrdered to groundStation.orderTaken;
        message temperature of TemperatureReading
            from camera.temperatureRead to satellite.overheatFound;
        message resumeCommand of ResumeImaging
            from groundStation.commandSent to satellite.commandReceived;
        message alarm of OverheatAlarm
            from satellite.alarmSent to groundStation.alarmReceived;
        message alarmDisplay of OverheatAlarm
            from groundStation.alarmShown to controller.alarmSeen;
        message rejection of CommandRejection
            from satellite.commandRejected to groundStation.rejectionReceived;
        message rejectionDisplay of CommandRejection
            from groundStation.rejectionShown to controller.rejectionSeen;
    }

    view crossingView : SequenceView {
        expose CommandCrossesAlarm;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_crossing_messages.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:163aedfa63eab1c1943b7e6a851858ea297fcd841c473f59c07dfe9f33c19373") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The command to resume imaging and the overheat alarm are in\nflight at the same time, 270 ms each way. "))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "satellite::alarmSent")) (flowTarget (reference "groundStation::alarmReceived")) (flowPayloadType (reference "OverheatAlarm")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "groundStation::alarmShown")) (flowTarget (reference "controller::alarmSeen")) (flowPayloadType (reference "OverheatAlarm")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Camera")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FlightController")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GroundStation")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "satellite::commandRejected")) (flowTarget (reference "groundStation::rejectionReceived")) (flowPayloadType (reference "CommandRejection")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "groundStation::rejectionShown")) (flowTarget (reference "controller::rejectionSeen")) (flowPayloadType (reference "CommandRejection")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "groundStation::commandSent")) (flowTarget (reference "satellite::commandReceived")) (flowPayloadType (reference "ResumeImaging")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "controller::resumeOrdered")) (flowTarget (reference "groundStation::orderTaken")) (flowPayloadType (reference "ResumeImaging")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Satellite")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "alarmSent")) (succession (reference "enterSafeMode")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "enterSafeMode")) (succession (reference "commandReceived")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (kind perform-action) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "camera::temperatureRead")) (flowTarget (reference "satellite::overheatFound")) (flowPayloadType (reference "TemperatureReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "CommandCrossesAlarm")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowSource) (ordinal 0))
      (authored-target "satellite::alarmSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowTarget) (ordinal 0))
      (authored-target "groundStation::alarmReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "OverheatAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowSource) (ordinal 0))
      (authored-target "groundStation::alarmShown")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowTarget) (ordinal 0))
      (authored-target "controller::alarmSeen")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "OverheatAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (kind featureTyping) (ordinal 0))
      (authored-target "Camera")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (kind featureTyping) (ordinal 0))
      (authored-target "FlightController")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (kind featureTyping) (ordinal 0))
      (authored-target "GroundStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowSource) (ordinal 0))
      (authored-target "satellite::commandRejected")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowTarget) (ordinal 0))
      (authored-target "groundStation::rejectionReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "CommandRejection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowSource) (ordinal 0))
      (authored-target "groundStation::rejectionShown")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowTarget) (ordinal 0))
      (authored-target "controller::rejectionSeen")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "CommandRejection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowSource) (ordinal 0))
      (authored-target "groundStation::commandSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowTarget) (ordinal 0))
      (authored-target "satellite::commandReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "ResumeImaging")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowSource) (ordinal 0))
      (authored-target "controller::resumeOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowTarget) (ordinal 0))
      (authored-target "groundStation::orderTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "ResumeImaging")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (kind featureTyping) (ordinal 0))
      (authored-target "Satellite")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "alarmSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0))
      (authored-target "enterSafeMode")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "enterSafeMode")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1))
      (authored-target "commandReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowSource) (ordinal 0))
      (authored-target "camera::temperatureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowTarget) (ordinal 0))
      (authored-target "satellite::overheatFound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "TemperatureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "CommandCrossesAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarm")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "alarmDisplay")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
      (type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
      (type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
      (type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejection")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "rejectionDisplay")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeCommand")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "resumeOrder")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
      (type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound")))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 48 17) (end 48 36)) (probe (position 48 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowSource) (ordinal 0) (authored-target "satellite::alarmSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 48 40) (end 48 67)) (probe (position 48 40))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowTarget) (ordinal 0) (authored-target "groundStation::alarmReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 47 25) (end 47 38)) (probe (position 47 25))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarm"))) (kind flowPayloadType) (ordinal 0) (authored-target "OverheatAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 50 17) (end 50 41)) (probe (position 50 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowSource) (ordinal 0) (authored-target "groundStation::alarmShown")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 50 45) (end 50 65)) (probe (position 50 45))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowTarget) (ordinal 0) (authored-target "controller::alarmSeen")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::alarmSeen")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 49 32) (end 49 45)) (probe (position 49 32))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::alarmDisplay"))) (kind flowPayloadType) (ordinal 0) (authored-target "OverheatAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::OverheatAlarm")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 38 26) (end 38 32)) (probe (position 38 26))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera"))) (kind featureTyping) (ordinal 0) (authored-target "Camera")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Camera")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 16 30) (end 16 46)) (probe (position 16 30))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller"))) (kind featureTyping) (ordinal 0) (authored-target "FlightController")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::FlightController")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 21 33) (end 21 46)) (probe (position 21 33))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation"))) (kind featureTyping) (ordinal 0) (authored-target "GroundStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::GroundStation")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 52 17) (end 52 42)) (probe (position 52 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowSource) (ordinal 0) (authored-target "satellite::commandRejected")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandRejected")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 52 46) (end 52 77)) (probe (position 52 46))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowTarget) (ordinal 0) (authored-target "groundStation::rejectionReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 51 29) (end 51 45)) (probe (position 51 29))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejection"))) (kind flowPayloadType) (ordinal 0) (authored-target "CommandRejection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 54 17) (end 54 45)) (probe (position 54 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowSource) (ordinal 0) (authored-target "groundStation::rejectionShown")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 54 49) (end 54 73)) (probe (position 54 49))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowTarget) (ordinal 0) (authored-target "controller::rejectionSeen")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 53 36) (end 53 52)) (probe (position 53 36))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::rejectionDisplay"))) (kind flowPayloadType) (ordinal 0) (authored-target "CommandRejection")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandRejection")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 46 17) (end 46 42)) (probe (position 46 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowSource) (ordinal 0) (authored-target "groundStation::commandSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::commandSent")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 46 46) (end 46 71)) (probe (position 46 46))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowTarget) (ordinal 0) (authored-target "satellite::commandReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 45 33) (end 45 46)) (probe (position 45 33))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeCommand"))) (kind flowPayloadType) (ordinal 0) (authored-target "ResumeImaging")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 42 17) (end 42 41)) (probe (position 42 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowSource) (ordinal 0) (authored-target "controller::resumeOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 42 45) (end 42 69)) (probe (position 42 45))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowTarget) (ordinal 0) (authored-target "groundStation::orderTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 41 31) (end 41 44)) (probe (position 41 31))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::resumeOrder"))) (kind flowPayloadType) (ordinal 0) (authored-target "ResumeImaging")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::ResumeImaging")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 29 29) (end 29 38)) (probe (position 29 29))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite"))) (kind featureTyping) (ordinal 0) (authored-target "Satellite")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::Satellite")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 35 18) (end 35 27)) (probe (position 35 18))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "alarmSent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::alarmSent")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 36 18) (end 36 31)) (probe (position 36 18))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0) (authored-target "enterSafeMode")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 35 33) (end 35 46)) (probe (position 35 33))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "enterSafeMode")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 36 37) (end 36 52)) (probe (position 36 37))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind occurrence-def) (name "CommandCrossesAlarm")) (named (kind part) (name "satellite")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1) (authored-target "commandReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::commandReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 44 17) (end 44 39)) (probe (position 44 17))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowSource) (ordinal 0) (authored-target "camera::temperatureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::camera::temperatureRead")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 44 43) (end 44 66)) (probe (position 44 43))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowTarget) (ordinal 0) (authored-target "satellite::overheatFound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::satellite::overheatFound")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 43 31) (end 43 49)) (probe (position 43 31))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm::temperature"))) (kind flowPayloadType) (ordinal 0) (authored-target "TemperatureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::TemperatureReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 57 24) (end 57 36)) (probe (position 57 24))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::crossingView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_crossing_messages.md") (range (start 58 15) (end 58 34)) (probe (position 58 15))
    (reference (id (source (node (document "memory://snapshot/sequence_crossing_messages.md") (path (named (kind package) (name "SatellitePass")) (named (kind view) (name "crossingView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "CommandCrossesAlarm")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_crossing_messages.md") (qualified-name "SatellitePass::CommandCrossesAlarm")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:e1b4af9efad0795fb809d0eb74b6d1340d5004cc35068c9bfe71681655060253",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_crossing_messages.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        13,
        19,
        13,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        8,
        15,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        17,
        16,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        30,
        16,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        29,
        17,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        34,
        18,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        34,
        19,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        17,
        21,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        33,
        21,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        29,
        22,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        34,
        23,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        34,
        24,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        34,
        25,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        34,
        26,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        34,
        27,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        17,
        29,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        29,
        29,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        29,
        30,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        34,
        31,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        27,
        32,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        29,
        33,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        34,
        34,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        12,
        35,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        18,
        35,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        33,
        35,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        12,
        36,
        53
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        18,
        36,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        37,
        36,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        38,
        17,
        38,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        38,
        26,
        38,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        39,
        29,
        39,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        41,
        16,
        41,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        41,
        31,
        41,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        42,
        17,
        42,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        42,
        45,
        42,
        69
      ]
    },
    {
      "document": 0,
      "range": [
        43,
        16,
        43,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        43,
        31,
        43,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        44,
        17,
        44,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        44,
        43,
        44,
        66
      ]
    },
    {
      "document": 0,
      "range": [
        45,
        16,
        45,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        45,
        33,
        45,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        46,
        17,
        46,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        46,
        46,
        46,
        71
      ]
    },
    {
      "document": 0,
      "range": [
        47,
        16,
        47,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        47,
        25,
        47,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        48,
        17,
        48,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        48,
        40,
        48,
        67
      ]
    },
    {
      "document": 0,
      "range": [
        49,
        16,
        49,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        49,
        32,
        49,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        50,
        17,
        50,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        50,
        45,
        50,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        51,
        16,
        51,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        51,
        29,
        51,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        52,
        17,
        52,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        52,
        46,
        52,
        77
      ]
    },
    {
      "document": 0,
      "range": [
        53,
        16,
        53,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        53,
        36,
        53,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        54,
        17,
        54,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        54,
        49,
        54,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        57,
        9,
        57,
        21
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::Camera"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::alarm"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::alarm::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::camera"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::camera::temperatureRead"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::controller"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::controller::alarmSeen"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::controller::rejectionSeen"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::controller::resumeOrdered"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::alarmReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::alarmShown"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::commandSent"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::orderTaken"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::rejectionReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::groundStation::rejectionShown"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::rejection"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::rejection::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::alarmSent"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::commandReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::commandRejected"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::enterSafeMode"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::satellite::overheatFound"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::temperature"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandCrossesAlarm::temperature::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::CommandRejection"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::FlightController"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::GroundStation"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::OverheatAlarm"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::ResumeImaging"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::Satellite"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::TemperatureReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "SatellitePass::crossingView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarm",
      "source": 45,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarm",
      "source": 46,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarm::",
      "source": 45,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarm::",
      "source": 46,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay",
      "source": 49,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay",
      "source": 50,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay::",
      "source": 49,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::alarmDisplay::",
      "source": 50,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejection",
      "source": 53,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejection",
      "source": 54,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejection::",
      "source": 53,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejection::",
      "source": 54,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay",
      "source": 57,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay",
      "source": 58,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay::",
      "source": 57,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::rejectionDisplay::",
      "source": 58,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand",
      "source": 41,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand",
      "source": 42,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand::",
      "source": 41,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeCommand::",
      "source": 42,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder",
      "source": 34,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder::",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::resumeOrder::",
      "source": 34,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::satellite",
      "source": 22,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::satellite",
      "source": 25,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::temperature",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::temperature",
      "source": 38,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::temperature::",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "SatellitePass::CommandCrossesAlarm::temperature::",
      "source": 38,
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
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 51,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 69,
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
      "ordinal": 47,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 49,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 109,
      "relationshipKind": "flowPayloadType",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 110,
      "relationshipKind": "flowSource",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 111,
      "relationshipKind": "flowTarget",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 48,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "flow",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 64,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "succession",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "flow",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "succession",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 60,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 61,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 63,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 65,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 143,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 59,
      "relationshipKind": "succession",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "flow",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 68,
      "relationshipKind": "succession",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 52,
      "relationshipKind": "flow",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 64,
      "relationshipKind": "succession",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 62,
      "relationshipKind": "succession",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 66,
      "relationshipKind": "succession",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 70,
      "relationshipKind": "flow",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "flowPayloadType",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "flowSource",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "flowTarget",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 71,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 73,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 163,
      "relationshipKind": "flowPayloadType",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 164,
      "relationshipKind": "flowSource",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 165,
      "relationshipKind": "flowTarget",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 72,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 74,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 53,
      "relationshipKind": "containment",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 55,
      "relationshipKind": "containment",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 126,
      "relationshipKind": "flowPayloadType",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 127,
      "relationshipKind": "flowSource",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 128,
      "relationshipKind": "flowTarget",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 54,
      "relationshipKind": "containment",
      "source": 24
    },
    {
      "kind": "relationship",
      "ordinal": 56,
      "relationshipKind": "containment",
      "source": 24
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "containment",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "flowPayloadType",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 76,
      "relationshipKind": "flowSource",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 77,
      "relationshipKind": "flowTarget",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "containment",
      "source": 26
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "containment",
      "source": 26
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "typing",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "succession",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "succession",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 48,
      "relationshipKind": "succession",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 49,
      "relationshipKind": "succession",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 29
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "succession",
      "source": 29
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "succession",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "flow",
      "source": 31
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "succession",
      "source": 32
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "succession",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "containment",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "containment",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 92,
      "relationshipKind": "flowPayloadType",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 93,
      "relationshipKind": "flowSource",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 94,
      "relationshipKind": "flowTarget",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "containment",
      "source": 35
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "containment",
      "source": 35
    }
  ],
  "selectedView": {
    "reference": 43,
    "kind": "sequence-view",
    "name": "crossingView",
    "source": 59
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 43,
        "origin": 27,
        "provenance": "authored",
        "reference": 75,
        "source": 0,
        "target": 27
      },
      {
        "kind": "flow",
        "navigation": 44,
        "origin": 27,
        "provenance": "implied",
        "reference": 166,
        "source": 54,
        "target": 45
      },
      {
        "kind": "containment",
        "navigation": 45,
        "origin": 28,
        "provenance": "authored",
        "reference": 87,
        "source": 27,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 45,
        "origin": 29,
        "provenance": "authored",
        "reference": 92,
        "source": 28,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 46,
        "origin": 30,
        "provenance": "authored",
        "reference": 88,
        "source": 27,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 46,
        "origin": 31,
        "provenance": "authored",
        "reference": 93,
        "source": 30,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 48,
        "provenance": "authored",
        "reference": 76,
        "source": 0,
        "target": 48
      },
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 49,
        "provenance": "authored",
        "reference": 101,
        "source": 48,
        "target": 49
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 1,
        "provenance": "authored",
        "reference": 77,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 51,
        "origin": 32,
        "provenance": "authored",
        "reference": 78,
        "source": 0,
        "target": 32
      },
      {
        "kind": "flow",
        "navigation": 52,
        "origin": 32,
        "provenance": "implied",
        "reference": 169,
        "source": 53,
        "target": 47
      },
      {
        "kind": "containment",
        "navigation": 53,
        "origin": 33,
        "provenance": "authored",
        "reference": 126,
        "source": 32,
        "target": 33
      },
      {
        "kind": "containment",
        "navigation": 53,
        "origin": 34,
        "provenance": "authored",
        "reference": 131,
        "source": 33,
        "target": 34
      },
      {
        "kind": "containment",
        "navigation": 54,
        "origin": 35,
        "provenance": "authored",
        "reference": 127,
        "source": 32,
        "target": 35
      },
      {
        "kind": "containment",
        "navigation": 54,
        "origin": 36,
        "provenance": "authored",
        "reference": 132,
        "source": 35,
        "target": 36
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 50,
        "provenance": "authored",
        "reference": 79,
        "source": 0,
        "target": 50
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 55,
        "provenance": "authored",
        "reference": 154,
        "source": 50,
        "target": 55
      },
      {
        "kind": "succession",
        "navigation": 23,
        "origin": 55,
        "provenance": "implied",
        "reference": 167,
        "source": 54,
        "target": 57
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 56,
        "provenance": "authored",
        "reference": 155,
        "source": 50,
        "target": 56
      },
      {
        "kind": "succession",
        "navigation": 26,
        "origin": 56,
        "provenance": "implied",
        "reference": 170,
        "source": 57,
        "target": 52
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 54,
        "provenance": "authored",
        "reference": 156,
        "source": 50,
        "target": 54
      },
      {
        "kind": "succession",
        "navigation": 18,
        "origin": 54,
        "provenance": "authored",
        "reference": 171,
        "source": 51,
        "target": 54
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 51,
        "provenance": "authored",
        "reference": 157,
        "source": 50,
        "target": 51
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 52,
        "provenance": "authored",
        "reference": 158,
        "source": 50,
        "target": 52
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 53,
        "provenance": "authored",
        "reference": 159,
        "source": 50,
        "target": 53
      },
      {
        "kind": "succession",
        "navigation": 21,
        "origin": 53,
        "provenance": "authored",
        "reference": 168,
        "source": 52,
        "target": 53
      },
      {
        "kind": "containment",
        "navigation": 19,
        "origin": 57,
        "provenance": "authored",
        "reference": 160,
        "source": 50,
        "target": 57
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 37,
        "provenance": "authored",
        "reference": 80,
        "source": 0,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 40,
        "provenance": "authored",
        "reference": 104,
        "source": 37,
        "target": 40
      },
      {
        "kind": "succession",
        "navigation": 5,
        "origin": 40,
        "provenance": "authored",
        "reference": 110,
        "source": 39,
        "target": 40
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 38,
        "provenance": "authored",
        "reference": 105,
        "source": 37,
        "target": 38
      },
      {
        "kind": "succession",
        "navigation": 6,
        "origin": 38,
        "provenance": "authored",
        "reference": 108,
        "source": 40,
        "target": 38
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 39,
        "provenance": "authored",
        "reference": 106,
        "source": 37,
        "target": 39
      },
      {
        "kind": "containment",
        "navigation": 31,
        "origin": 2,
        "provenance": "authored",
        "reference": 81,
        "source": 0,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 32,
        "origin": 2,
        "provenance": "implied",
        "reference": 109,
        "source": 39,
        "target": 43
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 3,
        "provenance": "authored",
        "reference": 147,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 4,
        "provenance": "authored",
        "reference": 152,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 5,
        "provenance": "authored",
        "reference": 148,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 6,
        "provenance": "authored",
        "reference": 153,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 35,
        "origin": 7,
        "provenance": "authored",
        "reference": 82,
        "source": 0,
        "target": 7
      },
      {
        "kind": "flow",
        "navigation": 36,
        "origin": 7,
        "provenance": "implied",
        "reference": 103,
        "source": 49,
        "target": 51
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 8,
        "provenance": "authored",
        "reference": 172,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 9,
        "provenance": "authored",
        "reference": 177,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 38,
        "origin": 10,
        "provenance": "authored",
        "reference": 173,
        "source": 7,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 38,
        "origin": 11,
        "provenance": "authored",
        "reference": 178,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 47,
        "origin": 12,
        "provenance": "authored",
        "reference": 83,
        "source": 0,
        "target": 12
      },
      {
        "kind": "flow",
        "navigation": 48,
        "origin": 12,
        "provenance": "implied",
        "reference": 119,
        "source": 42,
        "target": 40
      },
      {
        "kind": "containment",
        "navigation": 49,
        "origin": 13,
        "provenance": "authored",
        "reference": 94,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 49,
        "origin": 14,
        "provenance": "authored",
        "reference": 99,
        "source": 13,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 50,
        "origin": 15,
        "provenance": "authored",
        "reference": 95,
        "source": 12,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 50,
        "origin": 16,
        "provenance": "authored",
        "reference": 100,
        "source": 15,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 39,
        "origin": 17,
        "provenance": "authored",
        "reference": 84,
        "source": 0,
        "target": 17
      },
      {
        "kind": "flow",
        "navigation": 40,
        "origin": 17,
        "provenance": "implied",
        "reference": 121,
        "source": 44,
        "target": 52
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 18,
        "provenance": "authored",
        "reference": 140,
        "source": 17,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 19,
        "provenance": "authored",
        "reference": 145,
        "source": 18,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 42,
        "origin": 20,
        "provenance": "authored",
        "reference": 141,
        "source": 17,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 42,
        "origin": 21,
        "provenance": "authored",
        "reference": 146,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 41,
        "provenance": "authored",
        "reference": 85,
        "source": 0,
        "target": 41
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 42,
        "provenance": "authored",
        "reference": 111,
        "source": 41,
        "target": 42
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 42,
        "provenance": "authored",
        "reference": 118,
        "source": 45,
        "target": 42
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 43,
        "provenance": "authored",
        "reference": 112,
        "source": 41,
        "target": 43
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 44,
        "provenance": "authored",
        "reference": 113,
        "source": 41,
        "target": 44
      },
      {
        "kind": "succession",
        "navigation": 10,
        "origin": 44,
        "provenance": "authored",
        "reference": 123,
        "source": 43,
        "target": 44
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 45,
        "provenance": "authored",
        "reference": 114,
        "source": 41,
        "target": 45
      },
      {
        "kind": "succession",
        "navigation": 11,
        "origin": 45,
        "provenance": "authored",
        "reference": 122,
        "source": 44,
        "target": 45
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 46,
        "provenance": "authored",
        "reference": 115,
        "source": 41,
        "target": 46
      },
      {
        "kind": "succession",
        "navigation": 14,
        "origin": 46,
        "provenance": "authored",
        "reference": 124,
        "source": 47,
        "target": 46
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 47,
        "provenance": "authored",
        "reference": 116,
        "source": 41,
        "target": 47
      },
      {
        "kind": "succession",
        "navigation": 13,
        "origin": 47,
        "provenance": "authored",
        "reference": 120,
        "source": 42,
        "target": 47
      },
      {
        "kind": "containment",
        "navigation": 55,
        "origin": 22,
        "provenance": "authored",
        "reference": 86,
        "source": 0,
        "target": 22
      },
      {
        "kind": "flow",
        "navigation": 56,
        "origin": 22,
        "provenance": "implied",
        "reference": 125,
        "source": 46,
        "target": 38
      },
      {
        "kind": "containment",
        "navigation": 57,
        "origin": 23,
        "provenance": "authored",
        "reference": 133,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 57,
        "origin": 24,
        "provenance": "authored",
        "reference": 138,
        "source": 23,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 58,
        "origin": 25,
        "provenance": "authored",
        "reference": 134,
        "source": 22,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 58,
        "origin": 26,
        "provenance": "authored",
        "reference": 139,
        "source": 25,
        "target": 26
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        2,
        7,
        17,
        27,
        12,
        32,
        22
      ],
      "participants": [
        37,
        41,
        50,
        48
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              37,
              41,
              50,
              48
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              2,
              7,
              17,
              27,
              12,
              32,
              22
            ],
            "provenance": "direct"
          },
          {
            "kind": "members",
            "members": [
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
        "name": "CommandCrossesAlarm",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:d583eabec2e46ba56b93b16a8d662b301e85c20d4c0b09c0150d5b975f588493",
        "reference": 1,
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
        "metaclass": "Documentation",
        "multiplicity": null,
        "name": null,
        "notationRole": "annotation",
        "owner": 0,
        "presentationKey": "p:68009fe16c37a515dc1991948b32fc6b712e35c88ee5d5d9618c05846822d608",
        "reference": 44,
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
        "name": "resumeOrder",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:9633214d254b8a834825b0e6b3932895a1dc7a85ab8ca576e0f208e35420ee2a",
        "reference": 25,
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
        "presentationKey": "p:a7c54c7ad93ec1fc686149f0a4c2033a84b2a91e66881e3fd1abf2dac0036a6a",
        "reference": 65,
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
        "owner": 3,
        "presentationKey": "p:94c9cc77252abbd068b6da8352e909b462e8ec254a48f62ab8fcd8280ac0012d",
        "reference": 67,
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
        "presentationKey": "p:6be1e8e7e713d2345c13bfbcd10edb568d730d20a7b7fa725e122aad28f9038b",
        "reference": 66,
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
        "owner": 5,
        "presentationKey": "p:4ac51200dc1074b156efd3159b5dfc91e47bd4f72b06b95191335d2df4a8b22a",
        "reference": 68,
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
            "kind": "members",
            "members": [
              8,
              10
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "temperature",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:68d0bda5a72600b716c3adae25ccb5920becbfeae6038fbff4e890f7aab3e1ab",
        "reference": 34,
        "source": 35,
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
              9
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
        "owner": 7,
        "presentationKey": "p:873d9f120197e719b63bd0fcb5dcb0516abef632c83caae1f87d9858ebf99af3",
        "reference": 71,
        "source": 37,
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
        "owner": 8,
        "presentationKey": "p:b6b4ad59b06c43ead668d434ecce156027b0ea48e33551aa8a937f0c331816b2",
        "reference": 73,
        "source": 37,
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
              11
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
        "owner": 7,
        "presentationKey": "p:5454d40fbc574d9d0d6b204e8400e4159aa25843b0f35a18adaacc0804d992eb",
        "reference": 72,
        "source": 38,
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
        "owner": 10,
        "presentationKey": "p:4da4146981885e72853ea387c51107f8a9985d1e2af658f5c24ba2412100b965",
        "reference": 74,
        "source": 38,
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
              13,
              15
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "alarmDisplay",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:304a0135ef6bf5a8c85e0d092c0a6156c4dc227461fe22fe0896d4ba0b7436b7",
        "reference": 4,
        "source": 47,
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
              14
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
        "owner": 12,
        "presentationKey": "p:c31f724e216eb586b8a9b1706141449149ae8ffb1154f2220911d15fad5d0e99",
        "reference": 49,
        "source": 49,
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
        "owner": 13,
        "presentationKey": "p:b99c38c18b96f68204e3c0c558bd56f0825f106eb5d1ba2067dd83f75e18731e",
        "reference": 51,
        "source": 49,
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
              16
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
        "owner": 12,
        "presentationKey": "p:13c36c6b3e35c232e96b2fee138e3ee159397daa98d62f4c6b341b59deecf436",
        "reference": 50,
        "source": 50,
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
        "owner": 15,
        "presentationKey": "p:62b9cf5663f06ee5330dbda7b1269e55db93fc60faa8c08cc4a3cf03be33fbe6",
        "reference": 52,
        "source": 50,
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
              18,
              20
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "resumeCommand",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:2e9a71e74fb7d51d18dde52cd45f48e78a6c0aed531a50e8a4000825f843a400",
        "reference": 23,
        "source": 39,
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
              19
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
        "owner": 17,
        "presentationKey": "p:adfaea60fd7ae3aba1f3749260b92d64fd7c66f1e7d6178d1b00dd0841a80721",
        "reference": 61,
        "source": 41,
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
        "owner": 18,
        "presentationKey": "p:6204c9d1bd02e4f906aab121d6bb200e18e34488fd32d482834dfdc878c43574",
        "reference": 63,
        "source": 41,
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
              21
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
        "owner": 17,
        "presentationKey": "p:95db2c7485979d9d8d175abae6ad7d88c1e0a4d6a9ad4bed80df59b6178d50ad",
        "reference": 62,
        "source": 42,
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
        "owner": 20,
        "presentationKey": "p:85454f65d2f6e9c505a0a7bfd0c343a0618eb237fdc6abcbb2a3540877971125",
        "reference": 64,
        "source": 42,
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
              23,
              25
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "rejectionDisplay",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8a34fc4922cdf5256fe12b25e0498a3970b313e5fbf661609aef12d39d993669",
        "reference": 21,
        "source": 55,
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
              24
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
        "owner": 22,
        "presentationKey": "p:d2e9429c10ef12d341de998c42faefa2a12953acea4995c1fde82c4b156435c6",
        "reference": 57,
        "source": 57,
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
        "owner": 23,
        "presentationKey": "p:415af50f1665689b1935902d515036ffab515858f8e656378950e2336c28d153",
        "reference": 59,
        "source": 57,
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
              26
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
        "owner": 22,
        "presentationKey": "p:7cecc1a09c92144118b7dc4d309c5dab25e4bd730adec792df0ea837a7ee7a6c",
        "reference": 58,
        "source": 58,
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
        "owner": 25,
        "presentationKey": "p:ca7fa18f3a21f7029c07db46ad04282a4ce214f941ece2196628efa0e16b9eaa",
        "reference": 60,
        "source": 58,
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
              28,
              30
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "alarm",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:0a3c2ac45f3b6ef0a786022480f09b233c72ba014aa2b7dfac20d269a07b7444",
        "reference": 2,
        "source": 43,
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
              29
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
        "owner": 27,
        "presentationKey": "p:a1ed2e61cc53d5cabbbec783c4fdec163bbf205e9722c170a90da8f90f2af1d9",
        "reference": 45,
        "source": 45,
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
        "owner": 28,
        "presentationKey": "p:57c744f7f480fbab8e0171d080466ca4169df7b9024e70c97817a925e6ec17a1",
        "reference": 47,
        "source": 45,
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
              31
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
        "owner": 27,
        "presentationKey": "p:4a71f069d647bc3ee5338754e163f2545d4d141b058e6f91b37e37b9c173070f",
        "reference": 46,
        "source": 46,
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
        "owner": 30,
        "presentationKey": "p:7058a1bd3cc0b89f15446bf7bf43c23c725675daa3fdccf5afa12242919978bf",
        "reference": 48,
        "source": 46,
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
              33,
              35
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "rejection",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d6290268b46c09186cb22201f224f85198afdf7425e8eb175b25a9871880f573",
        "reference": 19,
        "source": 51,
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
              34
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
        "owner": 32,
        "presentationKey": "p:c7e828b8df08554a78e16ea3fee1e058f05191e3c307217f105b70892ac8d2e0",
        "reference": 53,
        "source": 53,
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
        "owner": 33,
        "presentationKey": "p:21c2813a43ae9298b9673962820dec9a44e1bae48c32739f39f808a70b215379",
        "reference": 55,
        "source": 53,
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
              36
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
        "owner": 32,
        "presentationKey": "p:5cbb23d0db342e2ec91298427a3a3500dd29ddba03e194d1f546e5604267dcec",
        "reference": 54,
        "source": 54,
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
        "owner": 35,
        "presentationKey": "p:d09e6fd4114c52aa446cba91a870f12029ac55c2626e9f5e2a6e2db896d733c9",
        "reference": 56,
        "source": 54,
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
              39,
              40,
              38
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
        "name": "controller",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:af1255f327817e57aed56338be02147026bbdc7a96a2bbab360e600fec5fb07a",
        "reference": 8,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "FlightController",
              "reference": 37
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
        "name": "rejectionSeen",
        "notationRole": "usage",
        "owner": 37,
        "presentationKey": "p:d9e7d7f477d2c89a309621133d538c05e2619b91f88d7156fdc0d9093dc07d59",
        "reference": 10,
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
        "name": "resumeOrdered",
        "notationRole": "usage",
        "owner": 37,
        "presentationKey": "p:b7968a30458fc5a44cce58339cb7f25b156f54e99ccdcc61bd1b6e86ed855598",
        "reference": 11,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "alarmSeen",
        "notationRole": "usage",
        "owner": 37,
        "presentationKey": "p:a084a14aef3e4fb3f074cbd4a0cbe3e7093434d572a181f671a885db072ef6db",
        "reference": 9,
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
            "kind": "occurrences",
            "members": [
              43,
              44,
              45,
              42,
              47,
              46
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
        "name": "groundStation",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:78e9ab92d6fe43ac332f48da116bbbffb1d9121fa9cff6f031faac4b0bf68d9c",
        "reference": 12,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "GroundStation",
              "reference": 38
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
        "name": "alarmShown",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:fa8d660652a31b2400dccbe8c9e21dff8898455bc5f3e7126f995732c152ea95",
        "reference": 14,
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
        "name": "orderTaken",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:e12a8143e58c524cb59951a50a5851afc39c786fc4ecec79a3fcc3deb7590767",
        "reference": 16,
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
        "name": "commandSent",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:92bc748078f43531e3fb2ca95c34cca09b38c9d8552368e8e66180461956a92e",
        "reference": 15,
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
        "name": "alarmReceived",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:21c4bdb65adb0ca20b79002915ae33668a5490c796124f063e3ffd12f09d13a5",
        "reference": 13,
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
        "name": "rejectionShown",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:4a8b8d6bc7eb853db842778513c53541b110210f2bb5316c83dd56b7b8d7533f",
        "reference": 18,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "rejectionReceived",
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:62e74aa92cdbd39909b9457f107ff2ca1c38b8e435ce1e784425800321528d97",
        "reference": 17,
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
              49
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
        "name": "camera",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d6badcdf27c213d26e6b49bf690f27dae8fffe7100675c19d150c65aec88c8be",
        "reference": 6,
        "source": 28,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Camera",
              "reference": 0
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
        "name": "temperatureRead",
        "notationRole": "usage",
        "owner": 48,
        "presentationKey": "p:c1a90130c784bd218b0b80dc4025c16560ba924bdb24b21e4f9aceb526782bff",
        "reference": 7,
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
            "kind": "actions",
            "members": [
              57
            ],
            "provenance": "direct"
          },
          {
            "kind": "occurrences",
            "members": [
              51,
              54,
              52,
              53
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
        "name": "satellite",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d587f4affb972edad22563519790a2b3bc9419c3011679eed7ee0af0c657fd43",
        "reference": 27,
        "source": 15,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Satellite",
              "reference": 41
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
        "name": "overheatFound",
        "notationRole": "usage",
        "owner": 50,
        "presentationKey": "p:07874a689391ea7c8f959eda1c95293c15e27bc49be5661c0326403d9bae77ee",
        "reference": 33,
        "source": 17,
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
        "name": "commandReceived",
        "notationRole": "usage",
        "owner": 50,
        "presentationKey": "p:054cd90ffaa361012dcaf7bb60d3995614326996c2e5dc9e9ee965546f7a991a",
        "reference": 30,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "commandRejected",
        "notationRole": "usage",
        "owner": 50,
        "presentationKey": "p:13c9b4158c382ebfb2567aa92f71155f8b62ded150409f0ecc2e3177cf6a6e6f",
        "reference": 31,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "alarmSent",
        "notationRole": "usage",
        "owner": 50,
        "presentationKey": "p:6e2820cdd65898fec87178ed14e51c18fa838447d26e69b0f40ebcde0c4d7ee5",
        "reference": 29,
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
        "owner": 50,
        "presentationKey": "p:4e17500a6ae3d153c7ed85b1f70d76b04a84f449b0b1c99a11afa054ea5511dd",
        "reference": 69,
        "source": 22,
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
        "owner": 50,
        "presentationKey": "p:c36e4d28087d146640725a46d05a970ec141d524cd7a8c2b2ccaaf52b123684d",
        "reference": 70,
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
        "metaclass": "PerformActionUsage",
        "multiplicity": null,
        "name": "enterSafeMode",
        "notationRole": "usage",
        "owner": 50,
        "presentationKey": "p:9b28e6d480e52aa4cd5172c53dd73f3c5eb2ea3c9c79763530700b35a8dc8eb3",
        "reference": 32,
        "source": 19,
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
        "navigation": 44,
        "provenance": "authored",
        "reference": 89,
        "source": 27,
        "target": {
          "reference": 39,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 45,
        "provenance": "authored",
        "reference": 90,
        "source": 27,
        "target": {
          "node": 54,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 46,
        "provenance": "authored",
        "reference": 91,
        "source": 27,
        "target": {
          "node": 45,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 29,
        "provenance": "authored",
        "reference": 102,
        "source": 48,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 52,
        "provenance": "authored",
        "reference": 128,
        "source": 32,
        "target": {
          "reference": 36,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 53,
        "provenance": "authored",
        "reference": 129,
        "source": 32,
        "target": {
          "node": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 54,
        "provenance": "authored",
        "reference": 130,
        "source": 32,
        "target": {
          "node": 47,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 16,
        "provenance": "authored",
        "reference": 161,
        "source": 50,
        "target": {
          "reference": 41,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 23,
        "provenance": "authored",
        "reference": 162,
        "source": 55,
        "target": {
          "node": 54,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 24,
        "provenance": "authored",
        "reference": 163,
        "source": 55,
        "target": {
          "node": 57,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 26,
        "provenance": "authored",
        "reference": 164,
        "source": 56,
        "target": {
          "node": 57,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 27,
        "provenance": "authored",
        "reference": 165,
        "source": 56,
        "target": {
          "node": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 107,
        "source": 37,
        "target": {
          "reference": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 32,
        "provenance": "authored",
        "reference": 149,
        "source": 2,
        "target": {
          "reference": 40,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 33,
        "provenance": "authored",
        "reference": 150,
        "source": 2,
        "target": {
          "node": 39,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 34,
        "provenance": "authored",
        "reference": 151,
        "source": 2,
        "target": {
          "node": 43,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 36,
        "provenance": "authored",
        "reference": 174,
        "source": 7,
        "target": {
          "reference": 42,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 37,
        "provenance": "authored",
        "reference": 175,
        "source": 7,
        "target": {
          "node": 49,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 38,
        "provenance": "authored",
        "reference": 176,
        "source": 7,
        "target": {
          "node": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 48,
        "provenance": "authored",
        "reference": 96,
        "source": 12,
        "target": {
          "reference": 39,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 49,
        "provenance": "authored",
        "reference": 97,
        "source": 12,
        "target": {
          "node": 42,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 50,
        "provenance": "authored",
        "reference": 98,
        "source": 12,
        "target": {
          "node": 40,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 40,
        "provenance": "authored",
        "reference": 142,
        "source": 17,
        "target": {
          "reference": 40,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 41,
        "provenance": "authored",
        "reference": 143,
        "source": 17,
        "target": {
          "node": 44,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 42,
        "provenance": "authored",
        "reference": 144,
        "source": 17,
        "target": {
          "node": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 8,
        "provenance": "authored",
        "reference": 117,
        "source": 41,
        "target": {
          "reference": 38,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 56,
        "provenance": "authored",
        "reference": 135,
        "source": 22,
        "target": {
          "reference": 36,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 57,
        "provenance": "authored",
        "reference": 136,
        "source": 22,
        "target": {
          "node": 46,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 58,
        "provenance": "authored",
        "reference": 137,
        "source": 22,
        "target": {
          "node": 38,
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
          "node": 39
        },
        {
          "follows": [
            0
          ],
          "lifeline": 1,
          "node": 43
        },
        {
          "follows": [],
          "lifeline": 3,
          "node": 49
        },
        {
          "follows": [
            2
          ],
          "lifeline": 2,
          "node": 51
        },
        {
          "follows": [
            1
          ],
          "lifeline": 1,
          "node": 44
        },
        {
          "follows": [
            4,
            14
          ],
          "lifeline": 2,
          "node": 52
        },
        {
          "follows": [
            3
          ],
          "lifeline": 2,
          "node": 54
        },
        {
          "follows": [
            4,
            6
          ],
          "lifeline": 1,
          "node": 45
        },
        {
          "follows": [
            7
          ],
          "lifeline": 1,
          "node": 42
        },
        {
          "follows": [
            8
          ],
          "lifeline": 0,
          "node": 40
        },
        {
          "follows": [
            5
          ],
          "lifeline": 2,
          "node": 53
        },
        {
          "follows": [
            8,
            10
          ],
          "lifeline": 1,
          "node": 47
        },
        {
          "follows": [
            11
          ],
          "lifeline": 1,
          "node": 46
        },
        {
          "follows": [
            9,
            12
          ],
          "lifeline": 0,
          "node": 38
        },
        {
          "follows": [
            6
          ],
          "lifeline": 2,
          "node": 57
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 37,
          "owner": null
        },
        {
          "head": "part",
          "node": 41,
          "owner": null
        },
        {
          "head": "part",
          "node": 50,
          "owner": null
        },
        {
          "head": "part",
          "node": 48,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "resumeOrder",
          "navigation": 31,
          "node": 2,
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
          "label": "temperature",
          "navigation": 35,
          "node": 7,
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
          "label": "resumeCommand",
          "navigation": 39,
          "node": 17,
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
          "label": "alarm",
          "navigation": 43,
          "node": 27,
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
        },
        {
          "label": "alarmDisplay",
          "navigation": 47,
          "node": 12,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 8,
            "status": "resolved"
          },
          "target": {
            "event": 9,
            "status": "resolved"
          }
        },
        {
          "label": "rejection",
          "navigation": 51,
          "node": 32,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 10,
            "status": "resolved"
          },
          "target": {
            "event": 11,
            "status": "resolved"
          }
        },
        {
          "label": "rejectionDisplay",
          "navigation": 55,
          "node": 22,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 12,
            "status": "resolved"
          },
          "target": {
            "event": 13,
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
            2,
            3
          ],
          "phase": null
        },
        {
          "events": [
            4,
            6
          ],
          "phase": null
        },
        {
          "events": [
            14
          ],
          "phase": null
        },
        {
          "events": [
            5,
            7
          ],
          "phase": null
        },
        {
          "events": [
            8,
            9
          ],
          "phase": null
        },
        {
          "events": [
            10,
            11
          ],
          "phase": null
        },
        {
          "events": [
            12,
            13
          ],
          "phase": null
        }
      ],
      "successions": [
        {
          "navigation": 5,
          "source": 0,
          "target": 9
        },
        {
          "navigation": 6,
          "source": 9,
          "target": 13
        },
        {
          "navigation": 10,
          "source": 1,
          "target": 4
        },
        {
          "navigation": 11,
          "source": 4,
          "target": 7
        },
        {
          "navigation": 12,
          "source": 7,
          "target": 8
        },
        {
          "navigation": 13,
          "source": 8,
          "target": 11
        },
        {
          "navigation": 14,
          "source": 11,
          "target": 12
        },
        {
          "navigation": 18,
          "source": 3,
          "target": 6
        },
        {
          "navigation": 21,
          "source": 5,
          "target": 10
        },
        {
          "navigation": 23,
          "source": 6,
          "target": 14
        },
        {
          "navigation": 26,
          "source": 14,
          "target": 5
        }
      ]
    }
  }
}

~~~
