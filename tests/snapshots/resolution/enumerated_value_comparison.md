# META
~~~ini
description=An enumerated value without a value of its own equals itself and differs from the others, so an assumption or a requirement on it is decided; it has no order
specification=OMG SysML 2.0 (formal/26-03-02), 8.3.8.2 EnumerationDefinition: enumeratedValues are EnumerationUsages "that have distinct, fixed values"
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## model.sysml
~~~sysml
package Modes {
    private import ScalarValues::*;
    enum def Mode { normal; degraded; }
    part def Pump { attribute mode : Mode; attribute load : Real; }
    requirement normalLimit {
        subject pump : Pump;
        assume constraint { pump.mode == Mode::normal }
        require constraint { pump.load <= 3 }
    }
    requirement notDegraded { subject pump : Pump; require constraint { pump.mode != Mode::degraded } }
    requirement sorted { subject pump : Pump; require constraint { pump.mode < Mode::degraded } }
    part busy : Pump { :>> mode = Mode::normal; :>> load = 4; }
    part failing : Pump { :>> mode = Mode::degraded; :>> load = 4; }
    part unset : Pump { :>> load = 4; }
    satisfy normalLimit by busy;
    satisfy normalLimit by failing;
    satisfy normalLimit by unset;
    satisfy notDegraded by busy;
    satisfy notDegraded by failing;
    satisfy sorted by busy;
}
~~~
