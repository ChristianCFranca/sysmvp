package WeatherStation {
    private import ScalarValues::*;
    private import SI::*;
    private import StandardViewDefinitions::*;

    item def Reading;
    item def Report;
    port def ReadingPort { in item reading : Reading; }
    port def ReportPort { out item report : Report; }

    // What an accept action waits for, in each of the forms of the textual notation.
    action def Watch {
        attribute wind : Real;
        attribute limit : Real;
        attribute noon : Time::TimeInstantValue;
        in ref part station : Station;
        action pause accept after 60 [s];
        then action daily accept at noon;
        then action gust accept when wind > limit;
        then action receive accept reading : Reading via station.readings;
        then action listen accept Reading;
        then accept after 5 [min];
        then action publish : Publish;
    }
    action def Publish;

    // A state's documentation, and its entry, do and exit actions in each of their forms.
    state def Modes {
        doc /* The modes of the station, from switch-on to the first
             * report. Only one is active at a time. */
        attribute samples : Integer;
        ref part station : Station;

        entry; then measuring;
        state measuring {
            doc /* Every reading is valid. */
            entry assign samples := 0;
            do action sampling : Watch;
            exit action notify send new Report() via station.reports;
        }
        state degraded {
            entry action { action raiseFlag; }
            do accept Reading;
        }
        state idle { entry; }
        transition first measuring accept after 10 [min] then degraded;
        transition first degraded accept Reading then idle;
    }
    state def Monitoring parallel {
        state windWatch;
        state rainWatch;
    }

    part def Sensor { port readings : ReadingPort; }
    part def UltrasonicSensor :> Sensor;
    enum def Site { enum airfield; enum harbour; }
    part def SensorChoice {
        attribute site : Site;
        variation part wind : Sensor {
            variant part cup : Sensor;
            variant part ultrasonic : UltrasonicSensor;
        }
        part rain : Sensor;
    }

    // The station's reading goes to its only part; what its action does with its own parameters
    // belongs to an action flow view.
    action def Write { out report : Report; }
    action def Compose {
        out report : Report;
        action write : Write { out report; }
        action check { in report : Report; }
        bind report = write.report;
        flow write.report to check.report;
    }
    part def Station {
        port readings : ReadingPort;
        port reports : ReportPort;
        part sensor : Sensor;
        bind readings = sensor.readings;
        perform action compose : Compose;
    }

    view accepts : ActionFlowView { expose Watch; }
    view modes : StateTransitionView { expose Modes; }
    view monitoring : StateTransitionView { expose Monitoring; }
    view choices : GeneralView { expose SensorChoice::**; expose Site; }
    view interior : InterconnectionView { expose Station; }
}
