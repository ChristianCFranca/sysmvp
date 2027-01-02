# META
~~~ini
description=An order that passes over a free event on the same lifeline, set by a succession alone
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_free_event_between.md
viewQualifiedName=TankFilling::fillTankView
~~~
# SOURCE
~~~sysml
package TankFilling {
    private import StandardViewDefinitions::*;

    part def Controller;
    part def Valve;
    part def FlowMeter;
    part def PressureSensor;

    item def OpenCommand;
    item def PressureReading;
    item def FlowReading;

    occurrence def FillTank {
        doc /* The flow settles after the valve opens. The pressure is read on its own schedule,
             * and may arrive before the first of the two, between them or after both. */
        ref part controller : Controller {
            event occurrence valveOpened;
            event occurrence pressureRead;
            event occurrence flowSettled;
            event occurrence fillingLogged;
            first valveOpened then flowSettled;
            first flowSettled then fillingLogged;
            first pressureRead then fillingLogged;
        }
        ref part valve : Valve {
            event occurrence openReceived;
        }
        ref part flowMeter : FlowMeter {
            event occurrence flowMeasured;
        }
        ref part pressureSensor : PressureSensor {
            event occurrence pressureMeasured;
        }
        message open of OpenCommand from controller.valveOpened to valve.openReceived;
        message pressure of PressureReading from pressureSensor.pressureMeasured to controller.pressureRead;
        message flowRate of FlowReading from flowMeter.flowMeasured to controller.flowSettled;
    }

    view fillTankView : SequenceView {
        expose FillTank;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_free_event_between.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:44032ffd38fdf850feb9fe12e1bc0068d92cf983dada8ddc070a9cbe58ae1903") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The flow settles after the valve opens. The pressure is read on its own schedule,\nand may arrive before the first of the two, between them or after both. "))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Controller")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "valveOpened")) (succession (reference "flowSettled")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "flowSettled")) (succession (reference "fillingLogged")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "pressureRead")) (succession (reference "fillingLogged")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FlowMeter")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "flowMeter::flowMeasured")) (flowTarget (reference "controller::flowSettled")) (flowPayloadType (reference "FlowReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "controller::valveOpened")) (flowTarget (reference "valve::openReceived")) (flowPayloadType (reference "OpenCommand")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "pressureSensor::pressureMeasured")) (flowTarget (reference "controller::pressureRead")) (flowPayloadType (reference "PressureReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "PressureSensor")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Valve")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "FillTank")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (kind featureTyping) (ordinal 0))
      (authored-target "Controller")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "valveOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0))
      (authored-target "flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0))
      (authored-target "pressureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1))
      (authored-target "fillingLogged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1))
      (authored-target "fillingLogged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (kind featureTyping) (ordinal 0))
      (authored-target "FlowMeter")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowSource) (ordinal 0))
      (authored-target "flowMeter::flowMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowTarget) (ordinal 0))
      (authored-target "controller::flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "FlowReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowSource) (ordinal 0))
      (authored-target "controller::valveOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowTarget) (ordinal 0))
      (authored-target "valve::openReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "OpenCommand")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowSource) (ordinal 0))
      (authored-target "pressureSensor::pressureMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowTarget) (ordinal 0))
      (authored-target "controller::pressureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "PressureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (kind featureTyping) (ordinal 0))
      (authored-target "PressureSensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (kind featureTyping) (ordinal 0))
      (authored-target "Valve")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "FillTank")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived"))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
      (type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
      (type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "flowRate")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "open")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind flow) (name "pressure")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
      (type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))
      (type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived")))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 15 30) (end 15 40)) (probe (position 15 30))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller"))) (kind featureTyping) (ordinal 0) (authored-target "Controller")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Controller")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 20 18) (end 20 29)) (probe (position 20 18))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "valveOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 21 18) (end 21 29)) (probe (position 21 18))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0) (authored-target "flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 22 18) (end 22 30)) (probe (position 22 18))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0) (authored-target "pressureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 20 35) (end 20 46)) (probe (position 20 35))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 21 35) (end 21 48)) (probe (position 21 35))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1) (authored-target "fillingLogged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 22 36) (end 22 49)) (probe (position 22 36))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind occurrence-def) (name "FillTank")) (named (kind part) (name "controller")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1) (authored-target "fillingLogged")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::fillingLogged")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 27 29) (end 27 38)) (probe (position 27 29))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter"))) (kind featureTyping) (ordinal 0) (authored-target "FlowMeter")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowMeter")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 35 45) (end 35 67)) (probe (position 35 45))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowSource) (ordinal 0) (authored-target "flowMeter::flowMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowMeter::flowMeasured")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 35 71) (end 35 93)) (probe (position 35 71))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowTarget) (ordinal 0) (authored-target "controller::flowSettled")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::flowSettled")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 35 28) (end 35 39)) (probe (position 35 28))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::flowRate"))) (kind flowPayloadType) (ordinal 0) (authored-target "FlowReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FlowReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 33 41) (end 33 63)) (probe (position 33 41))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowSource) (ordinal 0) (authored-target "controller::valveOpened")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::valveOpened")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 33 67) (end 33 85)) (probe (position 33 67))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowTarget) (ordinal 0) (authored-target "valve::openReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve::openReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 33 24) (end 33 35)) (probe (position 33 24))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::open"))) (kind flowPayloadType) (ordinal 0) (authored-target "OpenCommand")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::OpenCommand")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 34 49) (end 34 80)) (probe (position 34 49))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowSource) (ordinal 0) (authored-target "pressureSensor::pressureMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor::pressureMeasured")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 34 84) (end 34 107)) (probe (position 34 84))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowTarget) (ordinal 0) (authored-target "controller::pressureRead")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::controller::pressureRead")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 34 28) (end 34 43)) (probe (position 34 28))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressure"))) (kind flowPayloadType) (ordinal 0) (authored-target "PressureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 30 34) (end 30 48)) (probe (position 30 34))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::pressureSensor"))) (kind featureTyping) (ordinal 0) (authored-target "PressureSensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::PressureSensor")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 24 25) (end 24 30)) (probe (position 24 25))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank::valve"))) (kind featureTyping) (ordinal 0) (authored-target "Valve")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::Valve")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 38 24) (end 38 36)) (probe (position 38 24))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::fillTankView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_free_event_between.md") (range (start 39 15) (end 39 23)) (probe (position 39 15))
    (reference (id (source (node (document "memory://snapshot/sequence_free_event_between.md") (path (named (kind package) (name "TankFilling")) (named (kind view) (name "fillTankView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "FillTank")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_free_event_between.md") (qualified-name "TankFilling::FillTank")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:76e2e4acd24a6f21d48fc9b5bf474feba2f8a5d81496d5756af14ab20123b1a1",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_free_event_between.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        12,
        19,
        12,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        8,
        14,
        89
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        17,
        15,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        30,
        15,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        29,
        16,
        40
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
        29,
        18,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        29,
        19,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        12,
        20,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        18,
        20,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        35,
        20,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        12,
        21,
        49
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
        48
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        12,
        22,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        18,
        22,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        36,
        22,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        17,
        24,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        25,
        24,
        30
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
        17,
        27,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        29,
        27,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        29,
        28,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        17,
        30,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        34,
        30,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        29,
        31,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        16,
        33,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        24,
        33,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        41,
        33,
        63
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        67,
        33,
        85
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        16,
        34,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        28,
        34,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        49,
        34,
        80
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        84,
        34,
        107
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        16,
        35,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        28,
        35,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        45,
        35,
        67
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        71,
        35,
        93
      ]
    },
    {
      "document": 0,
      "range": [
        38,
        9,
        38,
        21
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::Controller"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller::fillingLogged"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller::flowSettled"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller::pressureRead"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::controller::valveOpened"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::flowMeter"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::flowMeter::flowMeasured"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::flowRate"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::flowRate::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::open"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::open::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::pressure"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::pressure::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::pressureSensor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::pressureSensor::pressureMeasured"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::valve"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FillTank::valve::openReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FlowMeter"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::FlowReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::OpenCommand"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::PressureReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::PressureSensor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::Valve"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "TankFilling::fillTankView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "TankFilling::FillTank",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "TankFilling::FillTank::controller",
      "source": 8,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "TankFilling::FillTank::controller",
      "source": 11,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "TankFilling::FillTank::controller",
      "source": 14,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::flowRate",
      "source": 36,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::flowRate",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::flowRate::",
      "source": 36,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::flowRate::",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::open",
      "source": 28,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::open",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::open::",
      "source": 28,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::open::",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::pressure",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "TankFilling::FillTank::pressure",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::pressure::",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "TankFilling::FillTank::pressure::",
      "source": 33,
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
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 28,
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
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 62,
      "relationshipKind": "typing",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 66,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 70,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 71,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 74,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "succession",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "flow",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "flowPayloadType",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "flowSource",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "flowTarget",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flowPayloadType",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowSource",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "flowTarget",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "flowPayloadType",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "flowSource",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "flowTarget",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 85,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "flow",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "typing",
      "source": 18
    }
  ],
  "selectedView": {
    "reference": 26,
    "kind": "sequence-view",
    "name": "fillTankView",
    "source": 38
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 2,
        "provenance": "authored",
        "reference": 43,
        "source": 0,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 27,
        "origin": 2,
        "provenance": "implied",
        "reference": 67,
        "source": 19,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 3,
        "provenance": "authored",
        "reference": 79,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 4,
        "provenance": "authored",
        "reference": 84,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 5,
        "provenance": "authored",
        "reference": 80,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 6,
        "provenance": "authored",
        "reference": 85,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 27,
        "provenance": "authored",
        "reference": 44,
        "source": 0,
        "target": 27
      },
      {
        "kind": "containment",
        "navigation": 19,
        "origin": 28,
        "provenance": "authored",
        "reference": 96,
        "source": 27,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 1,
        "provenance": "authored",
        "reference": 45,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 7,
        "provenance": "authored",
        "reference": 46,
        "source": 0,
        "target": 7
      },
      {
        "kind": "flow",
        "navigation": 35,
        "origin": 7,
        "provenance": "implied",
        "reference": 71,
        "source": 30,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 36,
        "origin": 8,
        "provenance": "authored",
        "reference": 72,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 36,
        "origin": 9,
        "provenance": "authored",
        "reference": 77,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 10,
        "provenance": "authored",
        "reference": 73,
        "source": 7,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 11,
        "provenance": "authored",
        "reference": 78,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 12,
        "provenance": "authored",
        "reference": 47,
        "source": 0,
        "target": 12
      },
      {
        "kind": "flow",
        "navigation": 31,
        "origin": 12,
        "provenance": "implied",
        "reference": 95,
        "source": 26,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 13,
        "provenance": "authored",
        "reference": 86,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 14,
        "provenance": "authored",
        "reference": 91,
        "source": 13,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 15,
        "provenance": "authored",
        "reference": 87,
        "source": 12,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 16,
        "provenance": "authored",
        "reference": 92,
        "source": 15,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 29,
        "provenance": "authored",
        "reference": 48,
        "source": 0,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 30,
        "provenance": "authored",
        "reference": 69,
        "source": 29,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 17,
        "provenance": "authored",
        "reference": 49,
        "source": 0,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 22,
        "provenance": "authored",
        "reference": 51,
        "source": 17,
        "target": 22
      },
      {
        "kind": "succession",
        "navigation": 9,
        "origin": 22,
        "provenance": "implied",
        "reference": 68,
        "source": 19,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 23,
        "provenance": "authored",
        "reference": 52,
        "source": 17,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 23,
        "provenance": "implied",
        "reference": 65,
        "source": 18,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 24,
        "provenance": "authored",
        "reference": 53,
        "source": 17,
        "target": 24
      },
      {
        "kind": "succession",
        "navigation": 15,
        "origin": 24,
        "provenance": "implied",
        "reference": 66,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 18,
        "provenance": "authored",
        "reference": 54,
        "source": 17,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 19,
        "provenance": "authored",
        "reference": 55,
        "source": 17,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 20,
        "provenance": "authored",
        "reference": 56,
        "source": 17,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 21,
        "provenance": "authored",
        "reference": 57,
        "source": 17,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 25,
        "provenance": "authored",
        "reference": 50,
        "source": 0,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 26,
        "provenance": "authored",
        "reference": 93,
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
        12,
        7
      ],
      "participants": [
        17,
        27,
        29,
        25
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              17,
              27,
              29,
              25
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              2,
              12,
              7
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
        "name": "FillTank",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:99174635ba42879a068d79c8c3017800987fb5da05c895bb5920d527c5d2c584",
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
        "presentationKey": "p:454f43b5bc7cb009a3ca8688ec57ae8a3fd79d56759880f1f02945c8caff043f",
        "reference": 27,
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
        "name": "open",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:4e3e6492797f3794d401093471c946aa8f17631dbfb90abbb76dcdb4bcea3708",
        "reference": 12,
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
        "presentationKey": "p:227687c7e5ce1ebbe4e743f10c0cf71ec1c7b5f516e5f8468d6e2834b1e603ff",
        "reference": 35,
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
        "owner": 3,
        "presentationKey": "p:fa1f25aeddaa7802499a4ff2c07d4fc9984709f6ad6c45836e872ad4e52560a0",
        "reference": 37,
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
        "presentationKey": "p:36b5b5789a67150b8ce08fd18596dc69f5e12bb107fe5824784a8b2d74ec3209",
        "reference": 36,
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
        "owner": 5,
        "presentationKey": "p:41594ee398912fcbef2560db6a865aef5c675c70a7b91472fa19edeaadd77f8f",
        "reference": 38,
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
        "name": "flowRate",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:5985579f0f98b4d9eb5af17c30da08bd26866721144d03db6582e0427061d338",
        "reference": 10,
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
        "presentationKey": "p:24a73ebb9191d9b3521261aa6b6bdce2276392ab82af4eaf763120b5bb1d9c87",
        "reference": 31,
        "source": 36,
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
        "presentationKey": "p:f19d4dd64c44a5511ba56b1d2de909154dd63bee9fb851ee863af84b45d34e15",
        "reference": 33,
        "source": 36,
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
        "presentationKey": "p:41ec3de288a185c34268c85353e3b215feeed7c4b859b7468567ca9b3708d8f6",
        "reference": 32,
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
        "owner": 10,
        "presentationKey": "p:e228790b25641cae1abbdba54a2305b162702d9cee572f2641679a96d8e20b34",
        "reference": 34,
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
        "name": "pressure",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d595e80fb89753a05efd60d58f00770fff80e878241515bcbfdb1aceda0faf88",
        "reference": 14,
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
        "presentationKey": "p:f46db5df82b3d2f3b8ad3f97d1aec0585676ac57fedb902abf061819eda8fd07",
        "reference": 39,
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
        "owner": 13,
        "presentationKey": "p:360a9d7199d8b9612b3f85fe25d81abf1f2fd385fc6551740521b65d39b58273",
        "reference": 41,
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
        "presentationKey": "p:9ad833872a16b5d9f81306f1018447d35fbc585b1547ef32208515b78bb9c073",
        "reference": 40,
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
        "owner": 15,
        "presentationKey": "p:4901b1a175c829b95b42b96eb560347e9f94efe3cf5f64922abee74a634f6565",
        "reference": 42,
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
            "kind": "occurrences",
            "members": [
              19,
              20,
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
        "name": "controller",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:b5919232262637419f22d93a705cf7f85096c719267c7c7f8d90b820db51c3bd",
        "reference": 2,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Controller",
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
        "name": "flowSettled",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:37fd90d44146de2080e9ccec31af252cd446aed39b446c9c9fd1325e7902ea5a",
        "reference": 5,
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
        "name": "valveOpened",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:b7f94bb4684460f123dcc35e1e45fc61e4cc85da67961beae40c5355196fec19",
        "reference": 7,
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
        "name": "pressureRead",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:e11b7eeef56c90afe63b96b31fb746823550fffb63ca1e704fabd4427da423e5",
        "reference": 6,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "fillingLogged",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:d9b62e30546d4845a39b2e8e915b258e440a0dd67506d4612208b283f5ccc250",
        "reference": 4,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 17,
        "presentationKey": "p:dc9362332f658ba10b57bc9e3369b1f7bd7c667ac6ebf27263355904c30661b2",
        "reference": 28,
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
        "owner": 17,
        "presentationKey": "p:c0a4bc58acac30fd1c98d163396fe0094f2a6f0cb6203cdff0d88ad324079918",
        "reference": 29,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 17,
        "presentationKey": "p:45b0dfdf755f5a9ab588f1601497464638ac80d4bb63509ccb850b1e51276c74",
        "reference": 30,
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
        "name": "pressureSensor",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:a0b3062e8c503746ff361e04295389274839cb7b9fa415a482e1fef29529bcd4",
        "reference": 16,
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "PressureSensor",
              "reference": 24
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
        "name": "pressureMeasured",
        "notationRole": "usage",
        "owner": 25,
        "presentationKey": "p:d71f0848689c46c4736eac2390d0f36aa863be2a2bcba60bace9ca7d594c787c",
        "reference": 17,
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
            "kind": "occurrences",
            "members": [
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
        "name": "valve",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:0d17c37aeecd1cefd4d2dfd81524a12f83475254e638a149e0553df113a2aa5b",
        "reference": 18,
        "source": 17,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Valve",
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
        "name": "openReceived",
        "notationRole": "usage",
        "owner": 27,
        "presentationKey": "p:f56ea3e1fac82f248049daf5c18b756fb9e6844aefbe6d27c9d3b43541af5c13",
        "reference": 19,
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
            "kind": "occurrences",
            "members": [
              30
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
        "name": "flowMeter",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:3ff66881282ef739249cb1d65ddd232c40a326030e082805222b550cf55f8bc0",
        "reference": 8,
        "source": 20,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "FlowMeter",
              "reference": 20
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
        "name": "flowMeasured",
        "notationRole": "usage",
        "owner": 29,
        "presentationKey": "p:b302ec4a43a9b483425e0fce4558c1914ee47ca6f96fafb9e9cc1478784a2b03",
        "reference": 9,
        "source": 22,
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
        "navigation": 27,
        "provenance": "authored",
        "reference": 81,
        "source": 2,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 28,
        "provenance": "authored",
        "reference": 82,
        "source": 2,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 29,
        "provenance": "authored",
        "reference": 83,
        "source": 2,
        "target": {
          "node": 28,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 18,
        "provenance": "authored",
        "reference": 97,
        "source": 27,
        "target": {
          "reference": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 35,
        "provenance": "authored",
        "reference": 74,
        "source": 7,
        "target": {
          "reference": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 36,
        "provenance": "authored",
        "reference": 75,
        "source": 7,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 37,
        "provenance": "authored",
        "reference": 76,
        "source": 7,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 31,
        "provenance": "authored",
        "reference": 88,
        "source": 12,
        "target": {
          "reference": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 32,
        "provenance": "authored",
        "reference": 89,
        "source": 12,
        "target": {
          "node": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 33,
        "provenance": "authored",
        "reference": 90,
        "source": 12,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 21,
        "provenance": "authored",
        "reference": 70,
        "source": 29,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 58,
        "source": 17,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 9,
        "provenance": "authored",
        "reference": 59,
        "source": 22,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 10,
        "provenance": "authored",
        "reference": 60,
        "source": 22,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 12,
        "provenance": "authored",
        "reference": 61,
        "source": 23,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 13,
        "provenance": "authored",
        "reference": 62,
        "source": 23,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 15,
        "provenance": "authored",
        "reference": 63,
        "source": 24,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 16,
        "provenance": "authored",
        "reference": 64,
        "source": 24,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 24,
        "provenance": "authored",
        "reference": 94,
        "source": 25,
        "target": {
          "reference": 24,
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
          "node": 19
        },
        {
          "follows": [
            0
          ],
          "lifeline": 1,
          "node": 28
        },
        {
          "follows": [],
          "lifeline": 3,
          "node": 26
        },
        {
          "follows": [
            2
          ],
          "lifeline": 0,
          "node": 20
        },
        {
          "follows": [],
          "lifeline": 2,
          "node": 30
        },
        {
          "follows": [
            0,
            4
          ],
          "lifeline": 0,
          "node": 18
        },
        {
          "follows": [
            3,
            5
          ],
          "lifeline": 0,
          "node": 21
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 17,
          "owner": null
        },
        {
          "head": "part",
          "node": 27,
          "owner": null
        },
        {
          "head": "part",
          "node": 29,
          "owner": null
        },
        {
          "head": "part",
          "node": 25,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "open",
          "navigation": 26,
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
          "label": "pressure",
          "navigation": 30,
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
          "label": "flowRate",
          "navigation": 34,
          "node": 7,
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
        },
        {
          "events": [
            6
          ],
          "phase": null
        }
      ],
      "successions": [
        {
          "navigation": 9,
          "source": 0,
          "target": 5
        },
        {
          "navigation": 12,
          "source": 5,
          "target": 6
        },
        {
          "navigation": 15,
          "source": 3,
          "target": 6
        }
      ]
    }
  }
}

~~~
