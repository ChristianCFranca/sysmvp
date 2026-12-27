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
