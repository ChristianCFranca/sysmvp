# META
~~~ini
description=A binding makes two features the same thing, so types that never share an instance by design are worth a warning; the specification has no rule that forbids it
specification=OMG SysML 2.0 (formal/26-03-02), 7.13.3 Bindings as Usages: a binding asserts that its two related features have the same values; docs/spec-interpretations.md
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    port def FuelPort;
    port def DieselPort :> FuelPort;
    part tank {
        port outlet : FuelPort;
        port untyped;
        part pump { port same : FuelPort; port special : DieselPort; port plain; }
        bind outlet = pump.same;
        bind outlet = pump.special;
        bind outlet = pump.plain;
        bind untyped = pump.same;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    port def FuelPort;
    port def WaterPort;
    part def Wheel;
    part def Door;
    part tank {
        port outlet : FuelPort;
        part wheel : Wheel;
        part pump { port inlet : WaterPort; part door : Door; }
        bind outlet = pump.inlet;
        bind wheel = pump.door;
    }
}
~~~
