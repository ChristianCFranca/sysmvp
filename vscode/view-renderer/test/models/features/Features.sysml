package Airfield {
    doc /* Compartment lines (SysML v2 8.2.3.4, 8.2.3.6 usage-cp, Tables 4 and 5): authored order,
           values, unnamed redefinitions, inherited members first in one compartment, and no
           implicit conjugate (7.12.3) in a port definition. */
    private import ScalarValues::*;
    private import ISQ::*;
    private import SI::*;

    enum def SurfaceKind {
        enum asphalt;
        enum concrete;
        enum grass;
    }
    item def Power;
    port def PowerPort {
        out item power : Power;
    }
    part def Lamp;
    part def Beacon;

    part def Runway {
        attribute designator : String;
        attribute length : LengthValue;
        attribute width : LengthValue;
        attribute surface : SurfaceKind;
        attribute isLit : Boolean;
        attribute wear : Real;
        port supply : PowerPort;
        port radio;
        action inspect;
    }
    part def GrassStrip :> Runway {
        attribute zone : String;
        attribute :>> surface = SurfaceKind::grass;
        attribute :>> length = 600 // surveyed
            [m];
        attribute strip redefines designator = "09  27";
        attribute :>> isLit default false;
        attribute :>> wear := 0.0;
        attribute mass :> ISQ::mass default = 12000 [kg];
        attribute usableLength : LengthValue = if isLit ? length - 60 [m] else length - 120 [m] - 2 * width;
        port backup : ~PowerPort;
        port : PowerPort :>> radio;
        action mow;
    }

    requirement def LitRunway {
        subject runway : Runway;
        attribute minimum : LengthValue;
        require constraint { runway.length >= minimum }
    }
    requirement litStrip : LitRunway {
        attribute :>> minimum = 500 [m];
    }

    view airfield : StandardViewDefinitions::GeneralView {
        expose Airfield::SurfaceKind;
        expose Airfield::PowerPort;
        expose Airfield::Runway;
        expose Airfield::GrassStrip;
    }
    view strip : StandardViewDefinitions::GeneralView {
        expose Airfield::GrassStrip;
        expose Airfield::litStrip;
    }
}
