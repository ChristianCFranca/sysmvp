# META
~~~ini
description=The value of a formula is worked out for the part it is read from: `small.total` uses the cost `small` gives its sensor, not the one the definition falls back on, and an inherited formula has a value in each part that inherits it, through the variant chosen there (`sonicStation` 0.2, `cupStation` 0.6)
specification=KerML 1.0 (formal/2025-09-01), 7.3.4.6 Feature Chaining: the values of `small.total` are those of `total` for the values of `small`
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## model.sysml
~~~sysml
package Rollup {
    private import ScalarValues::Real;
    part def Sensor { attribute cost : Real default 900; }
    part def Design {
        part sensor : Sensor;
        attribute total : Real = sensor.cost + 100;
    }
    part small : Design { part :>> sensor { :>> cost = 500; } }
    part usual : Design;
    part comparison {
        attribute smallTotal : Real = small.total;
        attribute usualTotal : Real = usual.total;
        attribute difference : Real = usualTotal - smallTotal;
        assert constraint { small.total <= 700 }
        assert constraint { usual.total <= 700 }
    }
    variation part def SensorChoice :> Sensor {
        variant part cups { :>> cost = 300; }
        variant part sonic { :>> cost = 700; }
    }
    part def Station {
        part design : Design { part :>> sensor : SensorChoice; }
        attribute margin : Real = 1 - design.total / 1000;
    }
    part sonicStation : Station { part :>> design { part :>> sensor = SensorChoice::sonic; } }
    part cupStation : Station { part :>> design { part :>> sensor = SensorChoice::cups; } }
}
~~~
