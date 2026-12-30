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
