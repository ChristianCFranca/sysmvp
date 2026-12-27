# META
~~~ini
description=A feature bound to a value is that value, so it has the types of the value too; a default or an initial value is no binding
specification=KerML 1.0 (formal/2025-09-01), 7.4.11 Feature Values: a feature value that is not a default and not initial is a binding, so that the feature and the value are the same; OMG SysML 2.0, 7.13.4
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    part def Wheel;
    part def Alloy :> Wheel;
    part def Car { variation part wheel : Wheel { variant part alloy : Alloy; } }
    part car : Car { part :>> wheel = wheel::alloy; }
    requirement light { subject rim : Alloy; }
    satisfy light by car.wheel;
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    part def Wheel;
    part def Alloy :> Wheel;
    part def Steel :> Wheel;
    part def Car { variation part wheel : Wheel { variant part alloy : Alloy; variant part steel : Steel; } }
    part car : Car { part :>> wheel = wheel::steel; }
    part other : Car { part :>> wheel default wheel::alloy; }
    requirement light { subject rim : Alloy; }
    satisfy light by car.wheel;
    satisfy light by other.wheel;
}
~~~
