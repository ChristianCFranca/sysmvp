# META
~~~ini
description=The quotient of two quantities of one kind has dimension 1, so it is a value of a feature without a unit; any other quotient is not
specification=OMG SysML 2.0 (formal/26-03-02), 9.8.9.1 Quantity Calculations Overview, p. 626: "A mathematical number or a quantity defined by DimensionOneValue has by definition quantity dimension 1"; the value of an attribute has the dimension of the attribute
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    private import ISQ::*;
    private import SI::*;
    private import MeasurementReferences::DimensionOneValue;
    private import ScalarValues::NumericalValue;
    part def Pump {
        attribute uptime : DurationValue = 80000 [h];
        attribute downtime : DurationValue = 48 [h];
        attribute availability : DimensionOneValue = uptime / (uptime + downtime);
        attribute number : NumericalValue = uptime / (uptime + downtime);
        attribute same : DurationValue = uptime * availability;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import ISQ::*;
    private import SI::*;
    private import MeasurementReferences::DimensionOneValue;
    part def Pump {
        attribute uptime : DurationValue = 80000 [h];
        attribute range : LengthValue = 10 [km];
        attribute speed : DimensionOneValue = 10 [km] / 2 [h];
    }
}
~~~
