// Two interfaces of the same definition between the same two ports, with their ends swapped:
// the engine drives the wheel, and in regenerative braking the wheel drives the engine back.
// Each interface carries the flow its definition declares, on its own line (8.2.3.16).
package HybridDrive {
    private import StandardViewDefinitions::*;

    item def Torque;

    port def ShaftPort {
        inout item torque : Torque;
    }

    interface def ShaftLink {
        end driver : ShaftPort;
        end driven : ShaftPort;
        flow driver.torque to driven.torque;
    }

    part def Motor {
        port shaft : ShaftPort;
    }

    part def Wheel {
        port hub : ShaftPort;
    }

    part def Drivetrain {
        part motor : Motor;
        part wheel : Wheel;

        interface drive : ShaftLink connect driver ::> motor.shaft to driven ::> wheel.hub;
        interface regen : ShaftLink connect driver ::> wheel.hub to driven ::> motor.shaft;
    }

    part drivetrain : Drivetrain;

    view links : InterconnectionView {
        expose drivetrain;
    }
}
