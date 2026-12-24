// Flows with no connection or interface under them: each is a line of its own.
package Heating {
    item def Water;
    item def Reading;
    item def Command;

    port def WaterPort {
        out item hot : Water;
        in item cold : Water;
    }
    port def ControlPort {
        out item setpoint : Command;
        out item stop : Command;
        in item temperature : Reading;
    }

    part def Boiler {
        port water : WaterPort;
        port control : ~ControlPort;
    }
    part def Radiator {
        port water : ~WaterPort;
    }
    part def Thermostat {
        port control : ControlPort;
        out item status : Reading;
    }
    part def Display {
        in item shown : Reading;
    }

    part def House {
        part boiler : Boiler;
        part radiator : Radiator;
        part thermostat : Thermostat;
        part display : Display;

        flow boiler.water.hot to radiator.water.hot;
        flow radiator.water.cold to boiler.water.cold;

        flow newSetpoint of Command from thermostat.control.setpoint to boiler.control.setpoint;
        succession flow thermostat.control.stop to boiler.control.stop;
        flow boiler.control.temperature to thermostat.control.temperature;

        flow thermostat.status to display.shown;
    }

    view circuits : StandardViewDefinitions::InterconnectionView {
        expose House;
    }
}
