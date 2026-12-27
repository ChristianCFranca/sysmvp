package AutolandApproach {
    private import StandardViewDefinitions::*;

    part def ControlTower;
    part def Pilot;
    part def FlightManagementSystem;
    part def Autopilot;
    part def IlsReceiver;
    part def RadioAltimeter;
    part def Autothrust;
    part def EngineControl;
    part def FlightControls;
    part def LandingGear;
    part def WheelBrakes;

    item def SpeedTarget;
    item def ThrustDemand;
    item def BeamDeviation;
    item def SurfaceDemand;
    item def ModeChange;
    item def CrewOrder;
    item def GearCommand;
    item def GearStatus;
    item def FlapCommand;
    item def FlapStatus;
    item def PositionReport;
    item def Clearance;
    item def CrewCall;
    item def HeightCallout;
    item def RadioHeight;
    item def WheelSpeed;
    item def BrakeStatus;

    occurrence def AutomaticLanding {
        doc /* From the final approach to the runway exit, with an automatic landing. */
        ref part tower : ControlTower {
            event occurrence finalCallReceived;
            then event occurrence landingClearanceSent;
            then event occurrence runwayVacatedReceived;
        }
        ref part pilotMonitoring : Pilot {
            event occurrence gearDownOrderReceived;
            then event occurrence gearDownSent;
            then event occurrence gearLockedReceived;
            then event occurrence fullFlapOrderReceived;
            then event occurrence fullFlapSent;
            then event occurrence flapsSetReceived;
            then event occurrence finalCallSent;
            then event occurrence landingClearanceReceived;
            then event occurrence clearedToLandSent;
            then event occurrence stabilizedSent;
            then event occurrence landingDecisionReceived;
            then event occurrence autobrakeActiveReceived;
            then event occurrence spoilersOutSent;
            then event occurrence seventyKnotsSent;
            then event occurrence runwayVacatedSent;
        }
        ref part pilotFlying : Pilot {
            event occurrence beamCapturedReceived;
            then event occurrence gearDownOrderSent;
            then event occurrence fullFlapOrderSent;
            then event occurrence clearedToLandReceived;
            then event occurrence oneThousandReceived;
            then event occurrence stabilizedReceived;
            then event occurrence minimumsReceived;
            then event occurrence landingDecisionSent;
            then event occurrence spoilersOutReceived;
            then event occurrence reverseThrustSent;
            then event occurrence seventyKnotsReceived;
            then event occurrence reverseStowedSent;
            then event occurrence autopilotOffSent;
        }
        ref part flightManagement : FlightManagementSystem {
            event occurrence approachSpeedSent;
        }
        ref part autopilot : Autopilot {
            event occurrence localizerReceived;
            then event occurrence bankDemandSent;
            then event occurrence glideSlopeReceived;
            then event occurrence pitchDemandSent;
            then event occurrence beamCapturedSent;
            then event occurrence flareHeightReceived;
            then event occurrence flareDemandSent;
            then event occurrence retardSent;
            then event occurrence rolloutSteeringSent;
            then event occurrence autopilotOffReceived;
        }
        ref part ilsReceiver : IlsReceiver {
            event occurrence localizerSent;
            then event occurrence glideSlopeSent;
        }
        ref part radioAltimeter : RadioAltimeter {
            event occurrence oneThousandSent;
            then event occurrence minimumsSent;
            then event occurrence flareHeightSent;
        }
        ref part autothrust : Autothrust {
            event occurrence approachSpeedReceived;
            then event occurrence speedHoldSent;
            then event occurrence retardReceived;
            then event occurrence idleThrustSent;
        }
        ref part engines : EngineControl {
            event occurrence speedHoldReceived;
            then event occurrence idleThrustReceived;
            then event occurrence reverseThrustReceived;
            then event occurrence reverseStowedReceived;
        }
        ref part flightControls : FlightControls {
            event occurrence bankDemandReceived;
            then event occurrence pitchDemandReceived;
            then event occurrence fullFlapReceived;
            then event occurrence flapsSetSent;
            then event occurrence flareDemandReceived;
            then event occurrence weightOnWheelsReceived;
            then event occurrence rolloutSteeringReceived;
        }
        ref part landingGear : LandingGear {
            event occurrence gearDownReceived;
            then event occurrence gearLockedSent;
            then event occurrence weightOnWheelsSent;
            then event occurrence wheelSpinUpSent;
        }
        ref part wheelBrakes : WheelBrakes {
            event occurrence wheelSpinUpReceived;
            then event occurrence autobrakeActiveSent;
        }
        message approachSpeed of SpeedTarget
            from flightManagement.approachSpeedSent to autothrust.approachSpeedReceived;
        message speedHold of ThrustDemand
            from autothrust.speedHoldSent to engines.speedHoldReceived;
        message localizer of BeamDeviation
            from ilsReceiver.localizerSent to autopilot.localizerReceived;
        message bankDemand of SurfaceDemand
            from autopilot.bankDemandSent to flightControls.bankDemandReceived;
        message glideSlope of BeamDeviation
            from ilsReceiver.glideSlopeSent to autopilot.glideSlopeReceived;
        message pitchDemand of SurfaceDemand
            from autopilot.pitchDemandSent to flightControls.pitchDemandReceived;
        message beamCaptured of ModeChange
            from autopilot.beamCapturedSent to pilotFlying.beamCapturedReceived;
        message gearDownOrder of CrewOrder
            from pilotFlying.gearDownOrderSent to pilotMonitoring.gearDownOrderReceived;
        message gearDown of GearCommand
            from pilotMonitoring.gearDownSent to landingGear.gearDownReceived;
        message gearLocked of GearStatus
            from landingGear.gearLockedSent to pilotMonitoring.gearLockedReceived;
        message fullFlapOrder of CrewOrder
            from pilotFlying.fullFlapOrderSent to pilotMonitoring.fullFlapOrderReceived;
        message fullFlap of FlapCommand
            from pilotMonitoring.fullFlapSent to flightControls.fullFlapReceived;
        message flapsSet of FlapStatus
            from flightControls.flapsSetSent to pilotMonitoring.flapsSetReceived;
        message finalCall of PositionReport
            from pilotMonitoring.finalCallSent to tower.finalCallReceived;
        message landingClearance of Clearance
            from tower.landingClearanceSent to pilotMonitoring.landingClearanceReceived;
        message clearedToLand of CrewCall
            from pilotMonitoring.clearedToLandSent to pilotFlying.clearedToLandReceived;
        message oneThousand of HeightCallout
            from radioAltimeter.oneThousandSent to pilotFlying.oneThousandReceived;
        message stabilized of CrewCall
            from pilotMonitoring.stabilizedSent to pilotFlying.stabilizedReceived;
        message minimums of HeightCallout
            from radioAltimeter.minimumsSent to pilotFlying.minimumsReceived;
        message landingDecision of CrewCall
            from pilotFlying.landingDecisionSent to pilotMonitoring.landingDecisionReceived;
        message flareHeight of RadioHeight
            from radioAltimeter.flareHeightSent to autopilot.flareHeightReceived;
        message flareDemand of SurfaceDemand
            from autopilot.flareDemandSent to flightControls.flareDemandReceived;
        message retard of ModeChange
            from autopilot.retardSent to autothrust.retardReceived;
        message idleThrust of ThrustDemand
            from autothrust.idleThrustSent to engines.idleThrustReceived;
        message weightOnWheels of GearStatus
            from landingGear.weightOnWheelsSent to flightControls.weightOnWheelsReceived;
        message wheelSpinUp of WheelSpeed
            from landingGear.wheelSpinUpSent to wheelBrakes.wheelSpinUpReceived;
        message autobrakeActive of BrakeStatus
            from wheelBrakes.autobrakeActiveSent to pilotMonitoring.autobrakeActiveReceived;
        message spoilersOut of CrewCall
            from pilotMonitoring.spoilersOutSent to pilotFlying.spoilersOutReceived;
        message reverseThrust of ThrustDemand
            from pilotFlying.reverseThrustSent to engines.reverseThrustReceived;
        message rolloutSteering of SurfaceDemand
            from autopilot.rolloutSteeringSent to flightControls.rolloutSteeringReceived;
        message seventyKnots of CrewCall
            from pilotMonitoring.seventyKnotsSent to pilotFlying.seventyKnotsReceived;
        message reverseStowed of ThrustDemand
            from pilotFlying.reverseStowedSent to engines.reverseStowedReceived;
        message autopilotOff of ModeChange
            from pilotFlying.autopilotOffSent to autopilot.autopilotOffReceived;
        message runwayVacated of PositionReport
            from pilotMonitoring.runwayVacatedSent to tower.runwayVacatedReceived;
    }

    view automaticLandingView : SequenceView {
        expose AutomaticLanding;
    }
}
