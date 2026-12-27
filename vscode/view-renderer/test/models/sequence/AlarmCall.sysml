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
