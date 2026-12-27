package SatelliteLaunch {
    private import StandardViewDefinitions::*;

    part def LaunchDirector;
    part def WeatherOfficer;
    part def RangeSafetyOfficer;
    part def GroundSequencer;
    part def PropellantPlant;
    part def UmbilicalArms;
    part def FlightComputer;
    part def InertialUnit;
    part def ThrustVectorControl;
    part def StageEngines;
    part def SeparationSystem;
    part def Fairing;
    part def Satellite;
    part def TelemetryLink;
    part def TrackingStation;

    item def PollQuestion;
    item def PollAnswer;
    item def ReadinessCheck;
    item def ReadinessStatus;
    item def LaunchAuthorization;
    item def ValveCommand;
    item def ValveStatus;
    item def PressureReading;
    item def PowerCommand;
    item def PowerStatus;
    item def AlignmentCommand;
    item def AlignmentStatus;
    item def NozzleCommand;
    item def NozzleStatus;
    item def TelemetryCommand;
    item def TelemetryFrame;
    item def ArmCommand;
    item def ArmStatus;
    item def IgnitionCommand;
    item def ThrustReading;
    item def ReleaseCommand;
    item def MotionReading;
    item def FlightCall;
    item def NozzleAngle;
    item def TrackPoint;
    item def ThrustCommand;
    item def LevelReading;
    item def SeparationCommand;
    item def SeparationStatus;

    occurrence def LaunchToOrbit {
        doc /* From the final poll to the release of the satellite. */
        ref part launchDirector : LaunchDirector {
            event occurrence weatherPollSent;
            then event occurrence weatherGoReceived;
            then event occurrence rangePollSent;
            then event occurrence rangeGoReceived;
            then event occurrence satellitePollSent;
            then event occurrence satelliteGoReceived;
            then event occurrence sequenceStartSent;
            then event occurrence liftoffCallReceived;
            then event occurrence trajectoryNominalReceived;
            then event occurrence separationCallReceived;
            then event occurrence missionSuccessReceived;
        }
        ref part weatherOfficer : WeatherOfficer {
            event occurrence weatherPollReceived;
            then event occurrence weatherGoSent;
        }
        ref part rangeSafety : RangeSafetyOfficer {
            event occurrence rangePollReceived;
            then event occurrence trackingCheckSent;
            then event occurrence trackingReadyReceived;
            then event occurrence rangeGoSent;
            then event occurrence positionTrackReceived;
            then event occurrence trajectoryNominalSent;
        }
        ref part groundSequencer : GroundSequencer {
            event occurrence sequenceStartReceived;
            then event occurrence stopToppingSent;
            then event occurrence toppingStoppedReceived;
            then event occurrence pressurizeTanksSent;
            then event occurrence tanksPressurizedReceived;
            then event occurrence internalPowerSent;
            then event occurrence flightReadyReceived;
            then event occurrence retractArmsSent;
            then event occurrence armsClearReceived;
            then event occurrence ignitionOrderSent;
            then event occurrence releaseRequestReceived;
            then event occurrence releaseClampsSent;
        }
        ref part propellantPlant : PropellantPlant {
            event occurrence stopToppingReceived;
            then event occurrence toppingStoppedSent;
            then event occurrence pressurizeTanksReceived;
            then event occurrence tanksPressurizedSent;
        }
        ref part umbilicals : UmbilicalArms {
            event occurrence retractArmsReceived;
            then event occurrence armsClearSent;
            then event occurrence releaseClampsReceived;
        }
        ref part flightComputer : FlightComputer {
            event occurrence internalPowerReceived;
            then event occurrence satelliteInternalPowerSent;
            then event occurrence satelliteOnBatteryReceived;
            then event occurrence alignCommandSent;
            then event occurrence alignedReceived;
            then event occurrence nozzleTestSent;
            then event occurrence nozzleTestPassedReceived;
            then event occurrence flightReadySent;
            then event occurrence telemetryOnSent;
            then event occurrence ignitionOrderReceived;
            then event occurrence firstStageIgnitionSent;
            then event occurrence thrustNominalReceived;
            then event occurrence releaseRequestSent;
            then event occurrence liftoffDetectedReceived;
            then event occurrence liftoffFrameSent;
            then event occurrence attitudeReceived;
            then event occurrence pitchOverSent;
            then event occurrence throttleDownSent;
            then event occurrence maximumPressurePassedReceived;
            then event occurrence throttleUpSent;
            then event occurrence propellantLowReceived;
            then event occurrence firstStageCutoffSent;
            then event occurrence cutoffConfirmedReceived;
            then event occurrence separateStagesSent;
            then event occurrence stagesSeparatedReceived;
            then event occurrence secondStageIgnitionSent;
            then event occurrence secondStageThrustReceived;
            then event occurrence fairingJettisonSent;
            then event occurrence fairingGoneReceived;
            then event occurrence separationFrameSent;
            then event occurrence orbitReachedReceived;
            then event occurrence secondStageCutoffSent;
            then event occurrence secondStageStoppedReceived;
            then event occurrence releaseSatelliteSent;
            then event occurrence satelliteReleasedReceived;
            then event occurrence orbitFrameSent;
        }
        ref part inertialUnit : InertialUnit {
            event occurrence alignCommandReceived;
            then event occurrence alignedSent;
            then event occurrence liftoffDetectedSent;
            then event occurrence attitudeSent;
            then event occurrence maximumPressurePassedSent;
            then event occurrence orbitReachedSent;
        }
        ref part thrustVector : ThrustVectorControl {
            event occurrence nozzleTestReceived;
            then event occurrence nozzleTestPassedSent;
            then event occurrence pitchOverReceived;
            then event occurrence gimbalSent;
        }
        ref part firstStage : StageEngines {
            event occurrence firstStageIgnitionReceived;
            then event occurrence thrustNominalSent;
            then event occurrence gimbalReceived;
            then event occurrence throttleDownReceived;
            then event occurrence throttleUpReceived;
            then event occurrence propellantLowSent;
            then event occurrence firstStageCutoffReceived;
            then event occurrence cutoffConfirmedSent;
        }
        ref part separation : SeparationSystem {
            event occurrence separateStagesReceived;
            then event occurrence stagesSeparatedSent;
            then event occurrence releaseSatelliteReceived;
            then event occurrence satelliteReleasedSent;
        }
        ref part secondStage : StageEngines {
            event occurrence secondStageIgnitionReceived;
            then event occurrence secondStageThrustSent;
            then event occurrence secondStageCutoffReceived;
            then event occurrence secondStageStoppedSent;
        }
        ref part fairing : Fairing {
            event occurrence fairingJettisonReceived;
            then event occurrence fairingGoneSent;
        }
        ref part satellite : Satellite {
            event occurrence satellitePollReceived;
            then event occurrence satelliteGoSent;
            then event occurrence satelliteInternalPowerReceived;
            then event occurrence satelliteOnBatterySent;
            then event occurrence satelliteBeaconSent;
        }
        ref part telemetry : TelemetryLink {
            event occurrence telemetryOnReceived;
            then event occurrence firstFrameSent;
            then event occurrence liftoffFrameReceived;
            then event occurrence liftoffDownlinkSent;
            then event occurrence separationFrameReceived;
            then event occurrence separationDownlinkSent;
            then event occurrence orbitFrameReceived;
            then event occurrence orbitDownlinkSent;
        }
        ref part trackingStation : TrackingStation {
            event occurrence trackingCheckReceived;
            then event occurrence trackingReadySent;
            then event occurrence firstFrameReceived;
            then event occurrence liftoffDownlinkReceived;
            then event occurrence liftoffCallSent;
            then event occurrence positionTrackSent;
            then event occurrence separationDownlinkReceived;
            then event occurrence separationCallSent;
            then event occurrence satelliteBeaconReceived;
            then event occurrence orbitDownlinkReceived;
            then event occurrence missionSuccessSent;
        }
        timeslice finalPoll {
            message weatherPoll of PollQuestion
                from launchDirector.weatherPollSent to weatherOfficer.weatherPollReceived;
            message weatherGo of PollAnswer
                from weatherOfficer.weatherGoSent to launchDirector.weatherGoReceived;
            message rangePoll of PollQuestion
                from launchDirector.rangePollSent to rangeSafety.rangePollReceived;
            message trackingCheck of ReadinessCheck
                from rangeSafety.trackingCheckSent to trackingStation.trackingCheckReceived;
            message trackingReady of ReadinessStatus
                from trackingStation.trackingReadySent to rangeSafety.trackingReadyReceived;
            message rangeGo of PollAnswer
                from rangeSafety.rangeGoSent to launchDirector.rangeGoReceived;
            message satellitePoll of PollQuestion
                from launchDirector.satellitePollSent to satellite.satellitePollReceived;
            message satelliteGo of PollAnswer
                from satellite.satelliteGoSent to launchDirector.satelliteGoReceived;
            message sequenceStart of LaunchAuthorization
                from launchDirector.sequenceStartSent to groundSequencer.sequenceStartReceived;
        }
        then timeslice automaticSequence {
            message stopTopping of ValveCommand
                from groundSequencer.stopToppingSent to propellantPlant.stopToppingReceived;
            message toppingStopped of ValveStatus
                from propellantPlant.toppingStoppedSent to groundSequencer.toppingStoppedReceived;
            message pressurizeTanks of ValveCommand
                from groundSequencer.pressurizeTanksSent to propellantPlant.pressurizeTanksReceived;
            message tanksPressurized of PressureReading
                from propellantPlant.tanksPressurizedSent to groundSequencer.tanksPressurizedReceived;
            message internalPower of PowerCommand
                from groundSequencer.internalPowerSent to flightComputer.internalPowerReceived;
            message satelliteInternalPower of PowerCommand
                from flightComputer.satelliteInternalPowerSent to satellite.satelliteInternalPowerReceived;
            message satelliteOnBattery of PowerStatus
                from satellite.satelliteOnBatterySent to flightComputer.satelliteOnBatteryReceived;
            message alignCommand of AlignmentCommand
                from flightComputer.alignCommandSent to inertialUnit.alignCommandReceived;
            message aligned of AlignmentStatus
                from inertialUnit.alignedSent to flightComputer.alignedReceived;
            message nozzleTest of NozzleCommand
                from flightComputer.nozzleTestSent to thrustVector.nozzleTestReceived;
            message nozzleTestPassed of NozzleStatus
                from thrustVector.nozzleTestPassedSent to flightComputer.nozzleTestPassedReceived;
            message flightReady of ReadinessStatus
                from flightComputer.flightReadySent to groundSequencer.flightReadyReceived;
            message telemetryOn of TelemetryCommand
                from flightComputer.telemetryOnSent to telemetry.telemetryOnReceived;
            message firstFrame of TelemetryFrame
                from telemetry.firstFrameSent to trackingStation.firstFrameReceived;
        }
        then timeslice ignition {
            message retractArms of ArmCommand
                from groundSequencer.retractArmsSent to umbilicals.retractArmsReceived;
            message armsClear of ArmStatus
                from umbilicals.armsClearSent to groundSequencer.armsClearReceived;
            message ignitionOrder of IgnitionCommand
                from groundSequencer.ignitionOrderSent to flightComputer.ignitionOrderReceived;
            message firstStageIgnition of IgnitionCommand
                from flightComputer.firstStageIgnitionSent to firstStage.firstStageIgnitionReceived;
            message thrustNominal of ThrustReading
                from firstStage.thrustNominalSent to flightComputer.thrustNominalReceived;
            message releaseRequest of ReleaseCommand
                from flightComputer.releaseRequestSent to groundSequencer.releaseRequestReceived;
            message releaseClamps of ReleaseCommand
                from groundSequencer.releaseClampsSent to umbilicals.releaseClampsReceived;
            message liftoffDetected of MotionReading
                from inertialUnit.liftoffDetectedSent to flightComputer.liftoffDetectedReceived;
            message liftoffFrame of TelemetryFrame
                from flightComputer.liftoffFrameSent to telemetry.liftoffFrameReceived;
            message liftoffDownlink of TelemetryFrame
                from telemetry.liftoffDownlinkSent to trackingStation.liftoffDownlinkReceived;
            message liftoffCall of FlightCall
                from trackingStation.liftoffCallSent to launchDirector.liftoffCallReceived;
        }
        then timeslice firstStageFlight {
            message attitude of MotionReading
                from inertialUnit.attitudeSent to flightComputer.attitudeReceived;
            message pitchOver of NozzleCommand
                from flightComputer.pitchOverSent to thrustVector.pitchOverReceived;
            message gimbal of NozzleAngle
                from thrustVector.gimbalSent to firstStage.gimbalReceived;
            message positionTrack of TrackPoint
                from trackingStation.positionTrackSent to rangeSafety.positionTrackReceived;
            message trajectoryNominal of FlightCall
                from rangeSafety.trajectoryNominalSent to launchDirector.trajectoryNominalReceived;
            message throttleDown of ThrustCommand
                from flightComputer.throttleDownSent to firstStage.throttleDownReceived;
            message maximumPressurePassed of MotionReading
                from inertialUnit.maximumPressurePassedSent to flightComputer.maximumPressurePassedReceived;
            message throttleUp of ThrustCommand
                from flightComputer.throttleUpSent to firstStage.throttleUpReceived;
            message propellantLow of LevelReading
                from firstStage.propellantLowSent to flightComputer.propellantLowReceived;
            message firstStageCutoff of ThrustCommand
                from flightComputer.firstStageCutoffSent to firstStage.firstStageCutoffReceived;
            message cutoffConfirmed of ThrustReading
                from firstStage.cutoffConfirmedSent to flightComputer.cutoffConfirmedReceived;
        }
        then timeslice stageSeparation {
            message separateStages of SeparationCommand
                from flightComputer.separateStagesSent to separation.separateStagesReceived;
            message stagesSeparated of SeparationStatus
                from separation.stagesSeparatedSent to flightComputer.stagesSeparatedReceived;
            message secondStageIgnition of IgnitionCommand
                from flightComputer.secondStageIgnitionSent to secondStage.secondStageIgnitionReceived;
            message secondStageThrust of ThrustReading
                from secondStage.secondStageThrustSent to flightComputer.secondStageThrustReceived;
            message fairingJettison of SeparationCommand
                from flightComputer.fairingJettisonSent to fairing.fairingJettisonReceived;
            message fairingGone of SeparationStatus
                from fairing.fairingGoneSent to flightComputer.fairingGoneReceived;
            message separationFrame of TelemetryFrame
                from flightComputer.separationFrameSent to telemetry.separationFrameReceived;
            message separationDownlink of TelemetryFrame
                from telemetry.separationDownlinkSent to trackingStation.separationDownlinkReceived;
            message separationCall of FlightCall
                from trackingStation.separationCallSent to launchDirector.separationCallReceived;
        }
        then timeslice orbitInjection {
            message orbitReached of MotionReading
                from inertialUnit.orbitReachedSent to flightComputer.orbitReachedReceived;
            message secondStageCutoff of ThrustCommand
                from flightComputer.secondStageCutoffSent to secondStage.secondStageCutoffReceived;
            message secondStageStopped of ThrustReading
                from secondStage.secondStageStoppedSent to flightComputer.secondStageStoppedReceived;
            message releaseSatellite of SeparationCommand
                from flightComputer.releaseSatelliteSent to separation.releaseSatelliteReceived;
            message satelliteReleased of SeparationStatus
                from separation.satelliteReleasedSent to flightComputer.satelliteReleasedReceived;
            message satelliteBeacon of TelemetryFrame
                from satellite.satelliteBeaconSent to trackingStation.satelliteBeaconReceived;
            message orbitFrame of TelemetryFrame
                from flightComputer.orbitFrameSent to telemetry.orbitFrameReceived;
            message orbitDownlink of TelemetryFrame
                from telemetry.orbitDownlinkSent to trackingStation.orbitDownlinkReceived;
            message missionSuccess of FlightCall
                from trackingStation.missionSuccessSent to launchDirector.missionSuccessReceived;
        }
    }

    view launchToOrbitView : SequenceView {
        expose LaunchToOrbit;
    }
}
