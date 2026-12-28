package PumpSatisfies {
    private import ScalarValues::Integer;
    private import StandardViewDefinitions::*;
    part def Component { attribute mass : Integer; }
    requirement def MaxMass {
        subject component : Component;
        attribute limit : Integer;
        require constraint { component.mass <= limit }
    }
    package Limits {
        requirement light : MaxMass { :>> limit = 8; }
        requirement strong : MaxMass { :>> limit = 100; }
        requirement short : MaxMass { :>> limit = 1; }
    }
    package Design {
        part def Flange :> Component {
            :>> mass = 9;
            satisfy Limits::light;
            not satisfy Limits::strong;
        }
        part casing : Component {
            :>> mass = 5;
            satisfy Limits::light;
            part rotor : Component { :>> mass = 3; satisfy Limits::light; }
            satisfy Limits::short by rotor;
        }
        part flange : Flange;
        part gasket : Component {
            requirement thin : MaxMass { :>> limit = 2; }
            satisfy thin;
            satisfy requirement soft : MaxMass { :>> limit = 3; }
        }
        part spareGasket :> gasket;
    }
    // The requirements are in the view: each satisfy is an arrow.
    view arrows : GeneralView {
        expose Limits::*;
        expose Design::*;
    }
    // They are not: each satisfy is a line of a compartment.
    view compartments : GeneralView {
        expose Design::Flange;
        expose Design::casing;
        expose Design::spareGasket;
    }
}
