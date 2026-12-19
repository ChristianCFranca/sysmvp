package Lighting {
    private import ScalarValues::*;
    private import ISQ::*;

    item def ElectricPower;
    item def Clicks;

    port def PowerPort { out item power : ElectricPower; }
    port def ClickPort { out item clicks : Clicks; }

    /** A user-defined keyword (#mop) from a metadata definition. */
    metadata def mop;
    metadata def safety;

    part def Pilot;
    part def LightingController {
        ref part operator : Pilot;
        port powerIn : ~PowerPort;
        port clickIn : ~ClickPort;
        port lampOut : PowerPort;
        #mop attribute switchTime : TimeValue;
        attribute lampCount : Integer;
    }
    #safety part def AircraftRadio { port clickOut : ClickPort; }
    part def RunwayLights {
        port powerIn : ~PowerPort;
        #mop attribute luminance : Real;
    }
    part def PowerGrid { port powerOut : PowerPort; }

    interface def ElectricInterface {
        end entryPort : PowerPort;
        end exitPort : ~PowerPort;
        flow of ElectricPower from entryPort.power to exitPort.power;
    }

    part def AirfieldLightingContext {
        part controller : LightingController;
        part radio : AircraftRadio;
        part lights : RunwayLights;
        part grid : PowerGrid;
        part backupGrid : PowerGrid;
        ref part pilot : Pilot;

        connect radio.clickOut to controller.clickIn;
        flow of Clicks from radio.clickOut.clicks to controller.clickIn.clicks;
        // The long form names the interface's ends; the short form binds them in order.
        interface mainFeed : ElectricInterface connect entryPort ::> grid.powerOut to exitPort ::> controller.powerIn;
        interface backupFeed : ElectricInterface connect backupGrid.powerOut to controller.powerIn;
        // A succession flow with no connection under it.
        succession flow lampFeed of ElectricPower from controller.lampOut.power to lights.powerIn.power;
    }

    action def Focus { in scene : Real; out image : Real; }
    action def Shoot { in image : Real; out picture : Real; }
    action def TakePicture {
        in scene : Real;
        out picture : Real;
        bind focus.scene = scene;
        action focus : Focus { in scene; out image; }
        succession flow focus.image to shoot.image;
        action shoot : Shoot { in image; out picture; }
        bind shoot.picture = picture;
    }

    action def Sequence {
        action aim : Focus;
        action fire : Shoot;
        succession s1 first aim then fire;
    }

    package Wiring {
        part def Fuse;
        part supply : PowerGrid;
        part lamps : RunwayLights;
        connect supply.powerOut to lamps.powerIn;
    }

    view wiring : StandardViewDefinitions::InterconnectionView { expose Wiring; }
    view airfield : StandardViewDefinitions::InterconnectionView { expose AirfieldLightingContext; }
    view takePicture : StandardViewDefinitions::ActionFlowView { expose TakePicture; }
    view structure : StandardViewDefinitions::GeneralView { expose LightingController; expose RunwayLights; expose AircraftRadio; }
    view sequence : StandardViewDefinitions::GeneralView { expose Sequence::**; }
}
