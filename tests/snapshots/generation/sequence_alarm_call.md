# META
~~~ini
description=Each message follows the one before it: the order is set from top to bottom
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_alarm_call.md
viewQualifiedName=AlarmCall::alarmCallView
~~~
# SOURCE
~~~sysml
package AlarmCall {
    private import StandardViewDefinitions::*;

    part def SmokeDetector;
    part def AlarmPanel;
    part def PhoneDialler;
    part def FireStation;

    item def SmokeSignal;
    item def EmergencyCall;

    occurrence def SmokeAtNight {
        doc /* A detector finds smoke in an empty building, and the panel calls for help. */
        ref part detector : SmokeDetector {
            event occurrence smokeFound;
        }
        ref part panel : AlarmPanel {
            event occurrence smokeNoted;
            then event occurrence callOrdered;
        }
        ref part dialler : PhoneDialler {
            event occurrence orderTaken;
            then event occurrence callPlaced;
        }
        ref part fireStation : FireStation {
            event occurrence callAnswered;
        }
        message smoke of SmokeSignal
            from detector.smokeFound to panel.smokeNoted;
        message callOrder of EmergencyCall
            from panel.callOrdered to dialler.orderTaken;
        message call of EmergencyCall
            from dialler.callPlaced to fireStation.callAnswered;
    }

    view alarmCallView : SequenceView {
        expose SmokeAtNight;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_alarm_call.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:0708df874e8eec666038202a8988dd007a2ef7ee0d78702b641079c0bc7b995d") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A detector finds smoke in an empty building, and the panel calls for help. "))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "dialler::callPlaced")) (flowTarget (reference "fireStation::callAnswered")) (flowPayloadType (reference "EmergencyCall")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "panel::callOrdered")) (flowTarget (reference "dialler::orderTaken")) (flowPayloadType (reference "EmergencyCall")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SmokeDetector")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "PhoneDialler")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FireStation")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "AlarmPanel")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "detector::smokeFound")) (flowTarget (reference "panel::smokeNoted")) (flowPayloadType (reference "SmokeSignal")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "SmokeAtNight")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowSource) (ordinal 0))
      (authored-target "dialler::callPlaced")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowTarget) (ordinal 0))
      (authored-target "fireStation::callAnswered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "EmergencyCall")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowSource) (ordinal 0))
      (authored-target "panel::callOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowTarget) (ordinal 0))
      (authored-target "dialler::orderTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "EmergencyCall")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (kind featureTyping) (ordinal 0))
      (authored-target "SmokeDetector")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (kind featureTyping) (ordinal 0))
      (authored-target "PhoneDialler")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (kind featureTyping) (ordinal 0))
      (authored-target "FireStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (kind featureTyping) (ordinal 0))
      (authored-target "AlarmPanel")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowSource) (ordinal 0))
      (authored-target "detector::smokeFound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowTarget) (ordinal 0))
      (authored-target "panel::smokeNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "SmokeSignal")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "SmokeAtNight")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "call")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "callOrder")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
      (type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
      (type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
      (type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
      (type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted")))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind occurrence-def) (name "SmokeAtNight")) (named (kind flow) (name "smoke")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 32 17) (end 32 35)) (probe (position 32 17))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowSource) (ordinal 0) (authored-target "dialler::callPlaced")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::callPlaced")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 32 39) (end 32 63)) (probe (position 32 39))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowTarget) (ordinal 0) (authored-target "fireStation::callAnswered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation::callAnswered")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 31 24) (end 31 37)) (probe (position 31 24))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::call"))) (kind flowPayloadType) (ordinal 0) (authored-target "EmergencyCall")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 30 17) (end 30 34)) (probe (position 30 17))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowSource) (ordinal 0) (authored-target "panel::callOrdered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::callOrdered")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 30 38) (end 30 56)) (probe (position 30 38))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowTarget) (ordinal 0) (authored-target "dialler::orderTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler::orderTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 29 29) (end 29 42)) (probe (position 29 29))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::callOrder"))) (kind flowPayloadType) (ordinal 0) (authored-target "EmergencyCall")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::EmergencyCall")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 13 28) (end 13 41)) (probe (position 13 28))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector"))) (kind featureTyping) (ordinal 0) (authored-target "SmokeDetector")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeDetector")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 20 27) (end 20 39)) (probe (position 20 27))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::dialler"))) (kind featureTyping) (ordinal 0) (authored-target "PhoneDialler")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::PhoneDialler")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 24 31) (end 24 42)) (probe (position 24 31))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::fireStation"))) (kind featureTyping) (ordinal 0) (authored-target "FireStation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::FireStation")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 16 25) (end 16 35)) (probe (position 16 25))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel"))) (kind featureTyping) (ordinal 0) (authored-target "AlarmPanel")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::AlarmPanel")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 28 17) (end 28 36)) (probe (position 28 17))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowSource) (ordinal 0) (authored-target "detector::smokeFound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::detector::smokeFound")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 28 40) (end 28 56)) (probe (position 28 40))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowTarget) (ordinal 0) (authored-target "panel::smokeNoted")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::panel::smokeNoted")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 27 25) (end 27 36)) (probe (position 27 25))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight::smoke"))) (kind flowPayloadType) (ordinal 0) (authored-target "SmokeSignal")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeSignal")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 35 25) (end 35 37)) (probe (position 35 25))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::alarmCallView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_alarm_call.md") (range (start 36 15) (end 36 27)) (probe (position 36 15))
    (reference (id (source (node (document "memory://snapshot/sequence_alarm_call.md") (path (named (kind package) (name "AlarmCall")) (named (kind view) (name "alarmCallView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "SmokeAtNight")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_alarm_call.md") (qualified-name "AlarmCall::SmokeAtNight")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:0fc000cc5ac98ca70aede8b8fd8ae2a8c4e01b90504969ef5f730a04a6fefba5",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_alarm_call.md",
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
        31
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        8,
        12,
        92
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        17,
        13,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        28,
        13,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        29,
        14,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        17,
        16,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        25,
        16,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        29,
        17,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        34,
        18,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        17,
        20,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        27,
        20,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        29,
        21,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        34,
        22,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        17,
        24,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        31,
        24,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        29,
        25,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        16,
        27,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        25,
        27,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        17,
        28,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        40,
        28,
        56
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        16,
        29,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        29,
        29,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        17,
        30,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        38,
        30,
        56
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        16,
        31,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        24,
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
        35
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        39,
        32,
        63
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        9,
        35,
        22
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::AlarmPanel"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::EmergencyCall"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::FireStation"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::PhoneDialler"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::call"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::call::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::callOrder"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::callOrder::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::detector"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::detector::smokeFound"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::dialler"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::dialler::callPlaced"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::dialler::orderTaken"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::fireStation"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::fireStation::callAnswered"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::panel"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::panel::callOrdered"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::panel::smokeNoted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::smoke"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeAtNight::smoke::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeDetector"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::SmokeSignal"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "AlarmCall::alarmCallView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::call",
      "source": 26,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::call",
      "source": 27,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::call::",
      "source": 26,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::call::",
      "source": 27,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::callOrder",
      "source": 22,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::callOrder",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::callOrder::",
      "source": 22,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::callOrder::",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::smoke",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::smoke",
      "source": 19,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::smoke::",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "AlarmCall::SmokeAtNight::smoke::",
      "source": 19,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flowPayloadType",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowSource",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "flowTarget",
      "source": 5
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
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 56,
      "relationshipKind": "flowPayloadType",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "flowSource",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "flowTarget",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 51,
      "relationshipKind": "typing",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "flow",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "typing",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "succession",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 73,
      "relationshipKind": "typing",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "flow",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "succession",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "flowPayloadType",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "flowSource",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "flowTarget",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 20
    }
  ],
  "selectedView": {
    "reference": 23,
    "kind": "sequence-view",
    "name": "alarmCallView",
    "source": 28
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 2,
        "provenance": "authored",
        "reference": 37,
        "source": 0,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 25,
        "origin": 2,
        "provenance": "implied",
        "reference": 65,
        "source": 23,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 3,
        "provenance": "authored",
        "reference": 45,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 4,
        "provenance": "authored",
        "reference": 50,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 5,
        "provenance": "authored",
        "reference": 46,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 6,
        "provenance": "authored",
        "reference": 51,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 16,
        "origin": 7,
        "provenance": "authored",
        "reference": 38,
        "source": 0,
        "target": 7
      },
      {
        "kind": "flow",
        "navigation": 17,
        "origin": 7,
        "provenance": "implied",
        "reference": 61,
        "source": 26,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 8,
        "provenance": "authored",
        "reference": 74,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 9,
        "provenance": "authored",
        "reference": 79,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 19,
        "origin": 10,
        "provenance": "authored",
        "reference": 75,
        "source": 7,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 19,
        "origin": 11,
        "provenance": "authored",
        "reference": 80,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 19,
        "provenance": "authored",
        "reference": 39,
        "source": 0,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 20,
        "provenance": "authored",
        "reference": 69,
        "source": 19,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 21,
        "provenance": "authored",
        "reference": 70,
        "source": 19,
        "target": 21
      },
      {
        "kind": "succession",
        "navigation": 8,
        "origin": 21,
        "provenance": "authored",
        "reference": 73,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 22,
        "provenance": "authored",
        "reference": 40,
        "source": 0,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 23,
        "provenance": "authored",
        "reference": 62,
        "source": 22,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 23,
        "provenance": "authored",
        "reference": 66,
        "source": 24,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 24,
        "provenance": "authored",
        "reference": 63,
        "source": 22,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 1,
        "provenance": "authored",
        "reference": 41,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 25,
        "provenance": "authored",
        "reference": 42,
        "source": 0,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 26,
        "provenance": "authored",
        "reference": 59,
        "source": 25,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 12,
        "provenance": "authored",
        "reference": 43,
        "source": 0,
        "target": 12
      },
      {
        "kind": "flow",
        "navigation": 21,
        "origin": 12,
        "provenance": "implied",
        "reference": 72,
        "source": 21,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 13,
        "provenance": "authored",
        "reference": 52,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 14,
        "provenance": "authored",
        "reference": 57,
        "source": 13,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 15,
        "provenance": "authored",
        "reference": 53,
        "source": 12,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 16,
        "provenance": "authored",
        "reference": 58,
        "source": 15,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 17,
        "provenance": "authored",
        "reference": 44,
        "source": 0,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 18,
        "provenance": "authored",
        "reference": 67,
        "source": 17,
        "target": 18
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        7,
        12,
        2
      ],
      "participants": [
        25,
        19,
        22,
        17
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              25,
              19,
              22,
              17
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              7,
              12,
              2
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
        "name": "SmokeAtNight",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:291cba3cbcea9aaa16a6b57f7fb54c13ee30463e1e8858d3e0159a12e26a288d",
        "reference": 4,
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
        "presentationKey": "p:9f8b823a0772efbc0bfadcaa6e2ca30e4fc9de8ff3f86a7317eeeaca48e5dc1b",
        "reference": 24,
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
        "name": "call",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:9b9cfa20edf46504e69976c8bd21bfb3bc4b64a1efa1dc59d64edf744b2e8d04",
        "reference": 5,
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
        "presentationKey": "p:e7d36cfea8ada3f77a6c682b0268b7adef146ffa367e4449f8223b8ae589850f",
        "reference": 25,
        "source": 26,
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
        "presentationKey": "p:7745e1a65824e33182a59fb26142050e67b781b4ad40774bcc1635f4597ac72d",
        "reference": 27,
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
        "presentationKey": "p:7644b3ee70f3baaf4c17dc325fc532e2f24508d3c1f666857b32f5d8fc60a302",
        "reference": 26,
        "source": 27,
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
        "presentationKey": "p:8bb9ef5453bdedbc67775aaeaf8621a80368182d4c0ec5367a920df86cc952af",
        "reference": 28,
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
        "name": "smoke",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:5f586edb2ae503c15b4c567679b04995c82c313f930d03349f04516527787053",
        "reference": 19,
        "source": 16,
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
        "presentationKey": "p:b0cec1257aaa76d3b3805cabc0860935983783f45217bfeb49ec2411e79ec6c1",
        "reference": 33,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 8,
        "presentationKey": "p:ffd024504456d1d0fb1f7d4f5de96655b6097643260d8053e13bc239172d5699",
        "reference": 35,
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
        "presentationKey": "p:73d971fecc971036fc1b9f03a511778911a41db1efecc8bebfe6e4a70e2e6a1f",
        "reference": 34,
        "source": 19,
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
        "presentationKey": "p:e6a80513eaf4ededc3c7b8bfa78ad7a960da0f40dbd13c73c019c40c3c84d653",
        "reference": 36,
        "source": 19,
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
        "name": "callOrder",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:731c07680cfd6f0176d5fe48bc61489b522bc2761b32df5b34974909694b1a3d",
        "reference": 7,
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
        "presentationKey": "p:840ebfeb33602e40ced0c6c76898842540a29d1054314077d25075b861ec2faa",
        "reference": 29,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 13,
        "presentationKey": "p:a2b397e0ef71a8e54890e30d89f039eed3c98466ce69f475731af453ac731321",
        "reference": 31,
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
        "presentationKey": "p:6fb544d1345807a4d3008dbf6995459084dcc2951e56f3e484ccc27818769438",
        "reference": 30,
        "source": 23,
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
        "presentationKey": "p:73db1038127628d59975c5427f66900c117edde864292e95472869f1613b9fb1",
        "reference": 32,
        "source": 23,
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
              18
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
        "name": "fireStation",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:26659761e34f7d5cb6ac9bcdb0f6110459ac30c5b48e91e04e9f0a2cbb5f7aeb",
        "reference": 14,
        "source": 13,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "FireStation",
              "reference": 2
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
        "name": "callAnswered",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:e0c11af2504195d3f0afd932973d1e19faedd037c97470a984d22dc837ae9d4b",
        "reference": 15,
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
              20,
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
        "name": "panel",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:076cb559b85f489a9d5f92f5c4ac51890ca2a08c30fa6248a03a4794738c0997",
        "reference": 16,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "AlarmPanel",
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
        "name": "smokeNoted",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:383d2bb248072e6f65c957b1e551e7702b50954d49c6ca310b6fa34886a849ee",
        "reference": 18,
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
        "name": "callOrdered",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:aa133873fe7f1b019da602d58e272a67cdd1c262bd3017cd22d1b29bf049b631",
        "reference": 17,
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
            "kind": "occurrences",
            "members": [
              24,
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
        "name": "dialler",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:4d3e4eca58fd197eec1fcb46a48a00f2ac478f09b872ff557709a5d29af8e29d",
        "reference": 11,
        "source": 9,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "PhoneDialler",
              "reference": 3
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
        "name": "callPlaced",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:a8da0ed4b5a4471019d1d3b630c07cb862e6819f8a489c53ccb949519b9193d3",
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
        "name": "orderTaken",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:1238eec2b89cf38765fa13a8b921e6df20d8ab5db9022669d506070ccf1b1fa1",
        "reference": 13,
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
            "kind": "occurrences",
            "members": [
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
        "name": "detector",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:7de134ed331ff307ae13924258992ec0672c064e5e6beefbf8108db932eadb0c",
        "reference": 9,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "SmokeDetector",
              "reference": 21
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
        "name": "smokeFound",
        "notationRole": "usage",
        "owner": 25,
        "presentationKey": "p:e1406c94265fcf1a3995a7be7750e81d5a18d9c8fe32e7f594917de58da5e0ae",
        "reference": 10,
        "source": 4,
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
        "navigation": 25,
        "provenance": "authored",
        "reference": 47,
        "source": 2,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 26,
        "provenance": "authored",
        "reference": 48,
        "source": 2,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 27,
        "provenance": "authored",
        "reference": 49,
        "source": 2,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 17,
        "provenance": "authored",
        "reference": 76,
        "source": 7,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 18,
        "provenance": "authored",
        "reference": 77,
        "source": 7,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 19,
        "provenance": "authored",
        "reference": 78,
        "source": 7,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 6,
        "provenance": "authored",
        "reference": 71,
        "source": 19,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 10,
        "provenance": "authored",
        "reference": 64,
        "source": 22,
        "target": {
          "reference": 3,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 60,
        "source": 25,
        "target": {
          "reference": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 21,
        "provenance": "authored",
        "reference": 54,
        "source": 12,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 22,
        "provenance": "authored",
        "reference": 55,
        "source": 12,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 23,
        "provenance": "authored",
        "reference": 56,
        "source": 12,
        "target": {
          "node": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 14,
        "provenance": "authored",
        "reference": 68,
        "source": 17,
        "target": {
          "reference": 2,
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
          "follows": [
            1
          ],
          "lifeline": 1,
          "node": 21
        },
        {
          "follows": [
            2
          ],
          "lifeline": 2,
          "node": 24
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
          "lifeline": 3,
          "node": 18
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 25,
          "owner": null
        },
        {
          "head": "part",
          "node": 19,
          "owner": null
        },
        {
          "head": "part",
          "node": 22,
          "owner": null
        },
        {
          "head": "part",
          "node": 17,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "smoke",
          "navigation": 16,
          "node": 7,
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
          "label": "callOrder",
          "navigation": 20,
          "node": 12,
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
          "label": "call",
          "navigation": 24,
          "node": 2,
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
            5
          ],
          "phase": null
        }
      ],
      "successions": [
        {
          "navigation": 8,
          "source": 1,
          "target": 2
        },
        {
          "navigation": 12,
          "source": 3,
          "target": 4
        }
      ]
    }
  }
}

~~~
