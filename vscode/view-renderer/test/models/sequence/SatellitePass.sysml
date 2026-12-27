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
