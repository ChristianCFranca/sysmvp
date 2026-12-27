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
