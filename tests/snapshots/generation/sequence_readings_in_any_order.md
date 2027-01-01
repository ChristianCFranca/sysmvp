# META
~~~ini
description=Three messages that the model leaves without an order, before one that waits for all of them
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_readings_in_any_order.md
viewQualifiedName=BedsideRound::hourlyRoundView
~~~
# SOURCE
~~~sysml
package BedsideRound {
    private import StandardViewDefinitions::*;

    part def PulseProbe;
    part def OxygenProbe;
    part def TemperatureProbe;
    part def BedsideMonitor;
    part def NurseDesk;

    item def PulseReading;
    item def OxygenReading;
    item def TemperatureReading;
    item def VitalSigns;

    occurrence def HourlyRound {
        doc /* Every hour. The three readings may arrive in any order,
             * and the summary waits for all of them. */
        ref part pulseProbe : PulseProbe {
            event occurrence pulseMeasured;
        }
        ref part oxygenProbe : OxygenProbe {
            event occurrence oxygenMeasured;
        }
        ref part temperatureProbe : TemperatureProbe {
            event occurrence temperatureMeasured;
        }
        ref part monitor : BedsideMonitor {
            event occurrence pulseStored;
            event occurrence oxygenStored;
            event occurrence temperatureStored;
            event occurrence summarySent;
            first pulseStored then summarySent;
            first oxygenStored then summarySent;
            first temperatureStored then summarySent;
        }
        ref part nurseDesk : NurseDesk {
            event occurrence summaryReceived;
            then event occurrence summaryRead;
        }
        message pulse of PulseReading
            from pulseProbe.pulseMeasured to monitor.pulseStored;
        message oxygen of OxygenReading
            from oxygenProbe.oxygenMeasured to monitor.oxygenStored;
        message temperature of TemperatureReading
            from temperatureProbe.temperatureMeasured to monitor.temperatureStored;
        message summary of VitalSigns
            from monitor.summarySent to nurseDesk.summaryReceived;
    }

    view hourlyRoundView : SequenceView {
        expose HourlyRound;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_readings_in_any_order.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:875d7eecca635c2c67e281105e8d130d7001b02e9ab8d1272a7c8335f4ac5dd6") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Every hour. The three readings may arrive in any order,\nand the summary waits for all of them. "))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BedsideMonitor")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "pulseStored")) (succession (reference "summarySent")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "oxygenStored")) (succession (reference "summarySent")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "temperatureStored")) (succession (reference "summarySent")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "NurseDesk")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryRead"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "oxygenProbe::oxygenMeasured")) (flowTarget (reference "monitor::oxygenStored")) (flowPayloadType (reference "OxygenReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "OxygenProbe")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "pulseProbe::pulseMeasured")) (flowTarget (reference "monitor::pulseStored")) (flowPayloadType (reference "PulseReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "PulseProbe")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "monitor::summarySent")) (flowTarget (reference "nurseDesk::summaryReceived")) (flowPayloadType (reference "VitalSigns")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "temperatureProbe::temperatureMeasured")) (flowTarget (reference "monitor::temperatureStored")) (flowPayloadType (reference "TemperatureReading")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "TemperatureProbe")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "HourlyRound")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (kind featureTyping) (ordinal 0))
      (authored-target "BedsideMonitor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "pulseStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0))
      (authored-target "oxygenStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0))
      (authored-target "temperatureStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1))
      (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1))
      (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (kind featureTyping) (ordinal 0))
      (authored-target "NurseDesk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowSource) (ordinal 0))
      (authored-target "oxygenProbe::oxygenMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowTarget) (ordinal 0))
      (authored-target "monitor::oxygenStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "OxygenReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (kind featureTyping) (ordinal 0))
      (authored-target "OxygenProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowSource) (ordinal 0))
      (authored-target "pulseProbe::pulseMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowTarget) (ordinal 0))
      (authored-target "monitor::pulseStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "PulseReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (kind featureTyping) (ordinal 0))
      (authored-target "PulseProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowSource) (ordinal 0))
      (authored-target "monitor::summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowTarget) (ordinal 0))
      (authored-target "nurseDesk::summaryReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "VitalSigns")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowSource) (ordinal 0))
      (authored-target "temperatureProbe::temperatureMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowTarget) (ordinal 0))
      (authored-target "monitor::temperatureStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "TemperatureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (kind featureTyping) (ordinal 0))
      (authored-target "TemperatureProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "HourlyRound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryRead"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryRead"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryRead"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured"))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryRead")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "oxygen")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "pulse")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "summary")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind flow) (name "temperature")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))
      (type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured")))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 26 27) (end 26 41)) (probe (position 26 27))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor"))) (kind featureTyping) (ordinal 0) (authored-target "BedsideMonitor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::BedsideMonitor")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 31 18) (end 31 29)) (probe (position 31 18))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "pulseStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 32 18) (end 32 30)) (probe (position 32 18))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 0) (authored-target "oxygenStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 33 18) (end 33 35)) (probe (position 33 18))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 0) (authored-target "temperatureStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 31 35) (end 31 46)) (probe (position 31 35))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 32 36) (end 32 47)) (probe (position 32 36))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 1))))) (kind succession) (ordinal 1) (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 33 41) (end 33 52)) (probe (position 33 41))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind occurrence-def) (name "HourlyRound")) (named (kind part) (name "monitor")) (anonymous (kind succession) (ordinal 2))))) (kind succession) (ordinal 1) (authored-target "summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 35 29) (end 35 38)) (probe (position 35 29))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk"))) (kind featureTyping) (ordinal 0) (authored-target "NurseDesk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::NurseDesk")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 42 17) (end 42 43)) (probe (position 42 17))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowSource) (ordinal 0) (authored-target "oxygenProbe::oxygenMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 42 47) (end 42 67)) (probe (position 42 47))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowTarget) (ordinal 0) (authored-target "monitor::oxygenStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::oxygenStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 41 26) (end 41 39)) (probe (position 41 26))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygen"))) (kind flowPayloadType) (ordinal 0) (authored-target "OxygenReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 20 31) (end 20 42)) (probe (position 20 31))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::oxygenProbe"))) (kind featureTyping) (ordinal 0) (authored-target "OxygenProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::OxygenProbe")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 40 17) (end 40 41)) (probe (position 40 17))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowSource) (ordinal 0) (authored-target "pulseProbe::pulseMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe::pulseMeasured")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 40 45) (end 40 64)) (probe (position 40 45))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowTarget) (ordinal 0) (authored-target "monitor::pulseStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::pulseStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 39 25) (end 39 37)) (probe (position 39 25))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulse"))) (kind flowPayloadType) (ordinal 0) (authored-target "PulseReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 17 30) (end 17 40)) (probe (position 17 30))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::pulseProbe"))) (kind featureTyping) (ordinal 0) (authored-target "PulseProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::PulseProbe")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 46 17) (end 46 36)) (probe (position 46 17))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowSource) (ordinal 0) (authored-target "monitor::summarySent")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::summarySent")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 46 40) (end 46 65)) (probe (position 46 40))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowTarget) (ordinal 0) (authored-target "nurseDesk::summaryReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::nurseDesk::summaryReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 45 27) (end 45 37)) (probe (position 45 27))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::summary"))) (kind flowPayloadType) (ordinal 0) (authored-target "VitalSigns")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::VitalSigns")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 44 17) (end 44 53)) (probe (position 44 17))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowSource) (ordinal 0) (authored-target "temperatureProbe::temperatureMeasured")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 44 57) (end 44 82)) (probe (position 44 57))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowTarget) (ordinal 0) (authored-target "monitor::temperatureStored")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::monitor::temperatureStored")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 43 31) (end 43 49)) (probe (position 43 31))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperature"))) (kind flowPayloadType) (ordinal 0) (authored-target "TemperatureReading")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureReading")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 23 36) (end 23 52)) (probe (position 23 36))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound::temperatureProbe"))) (kind featureTyping) (ordinal 0) (authored-target "TemperatureProbe")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::TemperatureProbe")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 49 27) (end 49 39)) (probe (position 49 27))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::hourlyRoundView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_readings_in_any_order.md") (range (start 50 15) (end 50 26)) (probe (position 50 15))
    (reference (id (source (node (document "memory://snapshot/sequence_readings_in_any_order.md") (path (named (kind package) (name "BedsideRound")) (named (kind view) (name "hourlyRoundView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "HourlyRound")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_readings_in_any_order.md") (qualified-name "BedsideRound::HourlyRound")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:ca3f73d16e595aa227a394a4c05e4c583bbc4adb0a07a551d26712690af4d62f",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_readings_in_any_order.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        14,
        19,
        14,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        8,
        16,
        56
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        17,
        17,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        30,
        17,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        29,
        18,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        17,
        20,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        31,
        20,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        29,
        21,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        17,
        23,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        36,
        23,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        29,
        24,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        17,
        26,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        27,
        26,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        29,
        27,
        40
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
        29,
        29,
        29,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        29,
        30,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        12,
        31,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        18,
        31,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        35,
        31,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        12,
        32,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        18,
        32,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        36,
        32,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        12,
        33,
        53
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        18,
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
        52
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        17,
        35,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        29,
        35,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        29,
        36,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        34,
        37,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        39,
        16,
        39,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        39,
        25,
        39,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        40,
        17,
        40,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        40,
        45,
        40,
        64
      ]
    },
    {
      "document": 0,
      "range": [
        41,
        16,
        41,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        41,
        26,
        41,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        42,
        17,
        42,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        42,
        47,
        42,
        67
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
        53
      ]
    },
    {
      "document": 0,
      "range": [
        44,
        57,
        44,
        82
      ]
    },
    {
      "document": 0,
      "range": [
        45,
        16,
        45,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        45,
        27,
        45,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        46,
        17,
        46,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        46,
        40,
        46,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        49,
        9,
        49,
        24
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::BedsideMonitor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor::oxygenStored"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor::pulseStored"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor::summarySent"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::monitor::temperatureStored"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::nurseDesk"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::nurseDesk::summaryRead"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::nurseDesk::summaryReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::oxygen"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::oxygen::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::oxygenProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::oxygenProbe::oxygenMeasured"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::pulse"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::pulse::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::pulseProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::pulseProbe::pulseMeasured"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::summary"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::summary::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::temperature"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::temperature::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::temperatureProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::HourlyRound::temperatureProbe::temperatureMeasured"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::NurseDesk"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::OxygenProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::OxygenReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::PulseProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::PulseReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::TemperatureProbe"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::TemperatureReading"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::VitalSigns"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "BedsideRound::hourlyRoundView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "BedsideRound::HourlyRound",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "BedsideRound::HourlyRound::monitor",
      "source": 17,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "BedsideRound::HourlyRound::monitor",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "BedsideRound::HourlyRound::monitor",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::oxygen",
      "source": 36,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::oxygen",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::oxygen::",
      "source": 36,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::oxygen::",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::pulse",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::pulse",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::pulse::",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::pulse::",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::summary",
      "source": 44,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::summary",
      "source": 45,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::summary::",
      "source": 44,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::summary::",
      "source": 45,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::temperature",
      "source": 40,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "BedsideRound::HourlyRound::temperature",
      "source": 41,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::temperature::",
      "source": 40,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "BedsideRound::HourlyRound::temperature::",
      "source": 41,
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
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 30,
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
      "ordinal": 36,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 25,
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
      "ordinal": 27,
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
      "ordinal": 52,
      "relationshipKind": "typing",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 56,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 60,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 61,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 64,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 65,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "succession",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "flow",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "succession",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "flowPayloadType",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "flowSource",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "flowTarget",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "containment",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 105,
      "relationshipKind": "typing",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "flow",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flowPayloadType",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowSource",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "flowTarget",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 83,
      "relationshipKind": "typing",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "flowPayloadType",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "flowSource",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "flowTarget",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 88,
      "relationshipKind": "flowPayloadType",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 89,
      "relationshipKind": "flowSource",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 90,
      "relationshipKind": "flowTarget",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "containment",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 110,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "flow",
      "source": 24
    }
  ],
  "selectedView": {
    "reference": 33,
    "kind": "sequence-view",
    "name": "hourlyRoundView",
    "source": 46
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 30,
        "origin": 7,
        "provenance": "authored",
        "reference": 54,
        "source": 0,
        "target": 7
      },
      {
        "kind": "flow",
        "navigation": 31,
        "origin": 7,
        "provenance": "implied",
        "reference": 105,
        "source": 23,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 8,
        "provenance": "authored",
        "reference": 96,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 9,
        "provenance": "authored",
        "reference": 101,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 10,
        "provenance": "authored",
        "reference": 97,
        "source": 7,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 11,
        "provenance": "authored",
        "reference": 102,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 34,
        "origin": 12,
        "provenance": "authored",
        "reference": 55,
        "source": 0,
        "target": 12
      },
      {
        "kind": "flow",
        "navigation": 35,
        "origin": 12,
        "provenance": "implied",
        "reference": 95,
        "source": 25,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 36,
        "origin": 13,
        "provenance": "authored",
        "reference": 86,
        "source": 12,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 36,
        "origin": 14,
        "provenance": "authored",
        "reference": 91,
        "source": 13,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 15,
        "provenance": "authored",
        "reference": 87,
        "source": 12,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 16,
        "provenance": "authored",
        "reference": 92,
        "source": 15,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 42,
        "origin": 17,
        "provenance": "authored",
        "reference": 56,
        "source": 0,
        "target": 17
      },
      {
        "kind": "flow",
        "navigation": 43,
        "origin": 17,
        "provenance": "implied",
        "reference": 80,
        "source": 30,
        "target": 38
      },
      {
        "kind": "containment",
        "navigation": 44,
        "origin": 18,
        "provenance": "authored",
        "reference": 106,
        "source": 17,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 44,
        "origin": 19,
        "provenance": "authored",
        "reference": 111,
        "source": 18,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 45,
        "origin": 20,
        "provenance": "authored",
        "reference": 107,
        "source": 17,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 45,
        "origin": 21,
        "provenance": "authored",
        "reference": 112,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 28,
        "provenance": "authored",
        "reference": 57,
        "source": 0,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 33,
        "provenance": "authored",
        "reference": 64,
        "source": 28,
        "target": 33
      },
      {
        "kind": "succession",
        "navigation": 18,
        "origin": 33,
        "provenance": "implied",
        "reference": 79,
        "source": 29,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 34,
        "provenance": "authored",
        "reference": 65,
        "source": 28,
        "target": 34
      },
      {
        "kind": "succession",
        "navigation": 21,
        "origin": 34,
        "provenance": "implied",
        "reference": 78,
        "source": 31,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 35,
        "provenance": "authored",
        "reference": 66,
        "source": 28,
        "target": 35
      },
      {
        "kind": "succession",
        "navigation": 24,
        "origin": 35,
        "provenance": "implied",
        "reference": 81,
        "source": 32,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 29,
        "provenance": "authored",
        "reference": 67,
        "source": 28,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 16,
        "origin": 30,
        "provenance": "authored",
        "reference": 68,
        "source": 28,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 31,
        "provenance": "authored",
        "reference": 69,
        "source": 28,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 32,
        "provenance": "authored",
        "reference": 70,
        "source": 28,
        "target": 32
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 1,
        "provenance": "authored",
        "reference": 58,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 36,
        "provenance": "authored",
        "reference": 59,
        "source": 0,
        "target": 36
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 37,
        "provenance": "authored",
        "reference": 82,
        "source": 36,
        "target": 37
      },
      {
        "kind": "succession",
        "navigation": 29,
        "origin": 37,
        "provenance": "authored",
        "reference": 85,
        "source": 38,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 28,
        "origin": 38,
        "provenance": "authored",
        "reference": 83,
        "source": 36,
        "target": 38
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 22,
        "provenance": "authored",
        "reference": 60,
        "source": 0,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 23,
        "provenance": "authored",
        "reference": 103,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 38,
        "origin": 2,
        "provenance": "authored",
        "reference": 61,
        "source": 0,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 39,
        "origin": 2,
        "provenance": "implied",
        "reference": 122,
        "source": 27,
        "target": 32
      },
      {
        "kind": "containment",
        "navigation": 40,
        "origin": 3,
        "provenance": "authored",
        "reference": 113,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 40,
        "origin": 4,
        "provenance": "authored",
        "reference": 118,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 5,
        "provenance": "authored",
        "reference": 114,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 6,
        "provenance": "authored",
        "reference": 119,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 24,
        "provenance": "authored",
        "reference": 62,
        "source": 0,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 25,
        "provenance": "authored",
        "reference": 93,
        "source": 24,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 26,
        "provenance": "authored",
        "reference": 63,
        "source": 0,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 27,
        "provenance": "authored",
        "reference": 120,
        "source": 26,
        "target": 27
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
        2,
        17
      ],
      "participants": [
        22,
        24,
        26,
        28,
        36
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              22,
              24,
              26,
              28,
              36
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              7,
              12,
              2,
              17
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
        "name": "HourlyRound",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:272ff9e2b9c47e1a3b4fce008704079c7dfd15ba71df779bc3e8bd57f4b87fb8",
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
        "presentationKey": "p:d584c309e49f7feeed8ee0acbe6f811b2dadd8f33ff36a66d93496a4cc17dfb8",
        "reference": 34,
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
        "name": "temperature",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:250ee9d9010c953f8103ec94971ccb8f3cebaa8adb0e97bf20fb0e40ba609483",
        "reference": 21,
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
        "presentationKey": "p:51a3075bb5e740c100a76a8c7db0e1dcaf507c0839c1d44c5efc6cace698a3cc",
        "reference": 50,
        "source": 40,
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
        "presentationKey": "p:027dde0558a03a18c1215950b89c8b8dcfd1e2add79b44b77fb56e9406c513d1",
        "reference": 52,
        "source": 40,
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
        "presentationKey": "p:5d3aee9124b224c78f8a761fa7740f6ab5327ec8905b7f4da926ef7a6a412675",
        "reference": 51,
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
        "owner": 5,
        "presentationKey": "p:8def722adf6448f4fb89a9223692a59f276fbec4f25d9ce6474406be7523dd96",
        "reference": 53,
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
        "name": "pulse",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8bb30d8f1bd02a50c4b8d2a62e5c8498ec4858f06dd1de7ed41de38d3cc34125",
        "reference": 15,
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
        "presentationKey": "p:c72f991eec9615f37fd6c20f8985f785a239a30de0c5a70a0ab266a8defe298c",
        "reference": 42,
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
        "owner": 8,
        "presentationKey": "p:b2fffcb071841fa3665d1da3583c36d1e675cfeb869070f8a685580c4b05f5ef",
        "reference": 44,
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
        "presentationKey": "p:50b69070c73354bc481443c0f38d2f87adf84b83768415247283c858c2af1d6e",
        "reference": 43,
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
        "owner": 10,
        "presentationKey": "p:3eced9b92ac43b18c3b627c51d880497fe2fc2a9a9e554e57b042a6c3a738ee9",
        "reference": 45,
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
        "name": "oxygen",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:ee879b9d11d00b8bcf22e10a61c8684f0acf034368c8ba601f509b9d558105e1",
        "reference": 11,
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
        "presentationKey": "p:fefd5ec18a2979e91fcc39c96e47c37f623620ffba1f3ab09db33cb54c274ac4",
        "reference": 38,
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
        "owner": 13,
        "presentationKey": "p:8d99db22ae56205d9fa897f983d9903baf2e4be870ac3aa26b2c442ed119a98f",
        "reference": 40,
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
        "presentationKey": "p:3d2a51a0a1a2c7bfbe08d12821aa1cd139674f26a5da135eaa5c666afbd5b52f",
        "reference": 39,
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
        "owner": 15,
        "presentationKey": "p:97f397ab02e6645ceb0bc531ec213eb70af676bca749b7248237031b63d3ef12",
        "reference": 41,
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
        "name": "summary",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:4974e347db77a06f607cf3b91905b3828a4b2a0082cc792b7382269058378e75",
        "reference": 19,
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
        "presentationKey": "p:5a4815e95e0737e9a823f3e9dc00eab59ed772297d9760ee4f2e19e82107ec06",
        "reference": 46,
        "source": 44,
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
        "presentationKey": "p:fa7973819c1bbe4acde8610870ad713d0c33312cd53ad4039fa25f75b0ea4163",
        "reference": 48,
        "source": 44,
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
        "presentationKey": "p:b6be18f3e5cf24b0e085eb8b3bf31d47143f0f7d536aafca1a7ccbc162adc71c",
        "reference": 47,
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
        "owner": 20,
        "presentationKey": "p:0089492e87e6c09b2e3bd499c9340cd0c279a5ddb45c8b74d436115b7aee3011",
        "reference": 49,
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
            "kind": "occurrences",
            "members": [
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
        "name": "pulseProbe",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:57492292b5a90e442e9173c25f19a9a855a49a350a616c688485e248894d2025",
        "reference": 17,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "PulseProbe",
              "reference": 28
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
        "name": "pulseMeasured",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:a3c5c6e453b2323cf84b9ba826ebb25ec0ca22522705a634d7d23bedfa20721f",
        "reference": 18,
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
        "name": "oxygenProbe",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d72b8f7078b1b1e4d45f5082abb99bba9e884668dcdca426f500b15e9d3b401b",
        "reference": 13,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "OxygenProbe",
              "reference": 26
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
        "name": "oxygenMeasured",
        "notationRole": "usage",
        "owner": 24,
        "presentationKey": "p:77f715d1e0bd21dcfb3507cb504ab3194b6bf76cff10965395a3654d7d994855",
        "reference": 14,
        "source": 7,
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
              27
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
        "name": "temperatureProbe",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:e06f7d49214c4a05ef3223cb781522866498e8d6c5f4e0134fc203ed11213ef1",
        "reference": 23,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "TemperatureProbe",
              "reference": 30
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
        "name": "temperatureMeasured",
        "notationRole": "usage",
        "owner": 26,
        "presentationKey": "p:6bfd859c668e048af64d852cada7f0266b00956beb7c3c06982d09518b67cd34",
        "reference": 24,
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
            "kind": "occurrences",
            "members": [
              29,
              31,
              32,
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
        "name": "monitor",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:1700d1f118660965e2ba19ea3f01735f11c796d7099eb834d9be541ad069ba22",
        "reference": 2,
        "source": 11,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "BedsideMonitor",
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
        "name": "pulseStored",
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:775e582c93124928ebd859dfc231a81afe1139110af4f92386093a6cc56cf4f1",
        "reference": 5,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "summarySent",
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:4c65691046d330706d6bea757d2223f8c438d540aa2e30798d11ea8119f0958c",
        "reference": 6,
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
        "name": "oxygenStored",
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:05b204c4e581101fafa657ae2c0497e52dfdf172370369ffe7c6604f6327fa39",
        "reference": 4,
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
        "name": "temperatureStored",
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:3db2f2795347789509aabf0d538cfba0a41b422232689628f6054d3d115d951a",
        "reference": 7,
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
        "owner": 28,
        "presentationKey": "p:8f66f9a2f075a2f893266568b8f4a789247a43b8e86a4130f83ad52a43c06dee",
        "reference": 35,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 28,
        "presentationKey": "p:8c9ecd985110baa45e20d4b79beb5b901377d3c2804ce3303a77668ddb9d862c",
        "reference": 36,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 28,
        "presentationKey": "p:b186f93f5af1920742793c19b891a7f151bbb833ff834a9be70de4ecfdfc7b29",
        "reference": 37,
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
              38,
              37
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
        "name": "nurseDesk",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:7a32cf523214f42acd501af302d4a868c9362e9141743ad986dc149dd47ada61",
        "reference": 8,
        "source": 26,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "NurseDesk",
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
        "name": "summaryRead",
        "notationRole": "usage",
        "owner": 36,
        "presentationKey": "p:d2980ac89283d19e6bed8777e8d9dd506fcff951e3e79cfa1f11ab93bd932596",
        "reference": 9,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "summaryReceived",
        "notationRole": "usage",
        "owner": 36,
        "presentationKey": "p:9c182cb78da95309118a94f46b8b74387cdef235628e2f78b1319e8a9e86a4b9",
        "reference": 10,
        "source": 28,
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
        "navigation": 31,
        "provenance": "authored",
        "reference": 98,
        "source": 7,
        "target": {
          "reference": 29,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 32,
        "provenance": "authored",
        "reference": 99,
        "source": 7,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 33,
        "provenance": "authored",
        "reference": 100,
        "source": 7,
        "target": {
          "node": 29,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 35,
        "provenance": "authored",
        "reference": 88,
        "source": 12,
        "target": {
          "reference": 27,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 36,
        "provenance": "authored",
        "reference": 89,
        "source": 12,
        "target": {
          "node": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 37,
        "provenance": "authored",
        "reference": 90,
        "source": 12,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 43,
        "provenance": "authored",
        "reference": 108,
        "source": 17,
        "target": {
          "reference": 32,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 44,
        "provenance": "authored",
        "reference": 109,
        "source": 17,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 45,
        "provenance": "authored",
        "reference": 110,
        "source": 17,
        "target": {
          "node": 38,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 12,
        "provenance": "authored",
        "reference": 71,
        "source": 28,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 18,
        "provenance": "authored",
        "reference": 72,
        "source": 33,
        "target": {
          "node": 29,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 19,
        "provenance": "authored",
        "reference": 73,
        "source": 33,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 21,
        "provenance": "authored",
        "reference": 74,
        "source": 34,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 22,
        "provenance": "authored",
        "reference": 75,
        "source": 34,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 24,
        "provenance": "authored",
        "reference": 76,
        "source": 35,
        "target": {
          "node": 32,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 25,
        "provenance": "authored",
        "reference": 77,
        "source": 35,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 27,
        "provenance": "authored",
        "reference": 84,
        "source": 36,
        "target": {
          "reference": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 104,
        "source": 22,
        "target": {
          "reference": 28,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 39,
        "provenance": "authored",
        "reference": 115,
        "source": 2,
        "target": {
          "reference": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 40,
        "provenance": "authored",
        "reference": 116,
        "source": 2,
        "target": {
          "node": 27,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 41,
        "provenance": "authored",
        "reference": 117,
        "source": 2,
        "target": {
          "node": 32,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 6,
        "provenance": "authored",
        "reference": 94,
        "source": 24,
        "target": {
          "reference": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 121,
        "source": 26,
        "target": {
          "reference": 30,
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
          "node": 23
        },
        {
          "follows": [
            0
          ],
          "lifeline": 3,
          "node": 29
        },
        {
          "follows": [],
          "lifeline": 1,
          "node": 25
        },
        {
          "follows": [
            2
          ],
          "lifeline": 3,
          "node": 31
        },
        {
          "follows": [],
          "lifeline": 2,
          "node": 27
        },
        {
          "follows": [
            4
          ],
          "lifeline": 3,
          "node": 32
        },
        {
          "follows": [
            1,
            3,
            5
          ],
          "lifeline": 3,
          "node": 30
        },
        {
          "follows": [
            6
          ],
          "lifeline": 4,
          "node": 38
        },
        {
          "follows": [
            7
          ],
          "lifeline": 4,
          "node": 37
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 22,
          "owner": null
        },
        {
          "head": "part",
          "node": 24,
          "owner": null
        },
        {
          "head": "part",
          "node": 26,
          "owner": null
        },
        {
          "head": "part",
          "node": 28,
          "owner": null
        },
        {
          "head": "part",
          "node": 36,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "pulse",
          "navigation": 30,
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
          "label": "oxygen",
          "navigation": 34,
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
          "label": "temperature",
          "navigation": 38,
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
        },
        {
          "label": "summary",
          "navigation": 42,
          "node": 17,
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
            6,
            7
          ],
          "phase": null
        },
        {
          "events": [
            8
          ],
          "phase": null
        }
      ],
      "successions": [
        {
          "navigation": 18,
          "source": 1,
          "target": 6
        },
        {
          "navigation": 21,
          "source": 3,
          "target": 6
        },
        {
          "navigation": 24,
          "source": 5,
          "target": 6
        },
        {
          "navigation": 29,
          "source": 7,
          "target": 8
        }
      ]
    }
  }
}

~~~
