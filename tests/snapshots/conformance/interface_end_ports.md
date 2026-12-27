# META
~~~ini
description=An interface connects ports, and each end takes the port its definition declares, whether the end is named or only listed in order; two unrelated port types with a feature of the same name leave the end with two features it cannot tell apart
specification=OMG SysML 2.0 (formal/26-03-02), 7.14.2 Interface Definitions and Usages: the ends of an interface are ports; 8.4.10.2: "the ends of an InterfaceUsage must also be ports"; KerML 1.0, 8.3.2.4.5 validateNamespaceDistinguishibility; docs/spec-interpretations.md for the two warnings
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## definitions.sysml
~~~sysml
package Definitions {
    item def Fuel;
    port def FuelPort { out item fuel : Fuel; }
    port def SpecialFuelPort :> FuelPort;
    port def WaterPort { out item water; }
    port def OilPort { out item fuel : Fuel; }
    interface def FuelLink {
        end port tank : FuelPort;
        end port engine : ~FuelPort;
        flow of Fuel from tank.fuel to engine.fuel;
    }
    part def Tank { port outlet : FuelPort; port special : SpecialFuelPort; port water : WaterPort; port oil : OilPort; }
    part def Engine { port inlet : ~FuelPort; port reversed : FuelPort; }
}
~~~
## valid.sysml
~~~sysml
package Valid {
    private import Definitions::*;
    part def Car {
        part tank : Tank;
        part engine : Engine;
        interface short : FuelLink connect tank.outlet to engine.inlet;
        interface named : FuelLink connect tank ::> tank.outlet to engine ::> engine.inlet;
        interface special : FuelLink connect tank.special to engine.inlet;
        interface untyped connect tank.outlet to engine.inlet;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import Definitions::*;
    part def Car {
        part tank : Tank;
        part engine : Engine;
        interface parts : FuelLink connect tank to engine;
        interface namedParts : FuelLink connect tank ::> tank to engine ::> engine;
        interface sameNames : FuelLink connect tank.oil to engine.inlet;
    }
}
~~~
## advice.sysml
~~~sysml
package Advice {
    private import Definitions::*;
    part def Car {
        part tank : Tank;
        part engine : Engine;
        interface short : FuelLink connect tank.outlet to engine.reversed;
        interface named : FuelLink connect tank ::> tank.outlet to engine ::> engine.reversed;
        interface unrelated : FuelLink connect tank.water to engine.inlet;
    }
}
~~~
