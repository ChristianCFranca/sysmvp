# META
~~~ini
description=A computed quantity is written in the simplest product of the units it came from, and a root has a unit where every unit has a whole exponent; the root of a length has none
specification=OMG SysML 2.0 (formal/26-03-02), 9.8.9.1 Quantity Calculations Overview: the unit of a product, a quotient or a power of quantities is the product, quotient or power of their units
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## model.sysml
~~~sysml
package Units {
    private import ISQ::*;
    private import SI::*;
    private import QuantityCalculations::sqrt;
    part values {
        attribute width : LengthValue = 3 [m];
        attribute height : LengthValue = 4 [m];
        attribute time : DurationValue = 2 [s];
        attribute mass : MassValue = 4 [kg];
        attribute diagonal : LengthValue = (width ** 2 + height ** 2) ** 0.5;
        attribute diagonalBySqrt : LengthValue = sqrt(width ** 2 + height ** 2);
        attribute area = width * height;
        attribute force = mass * width / time ** 2;
        attribute impulse = force * time;
        attribute endurance : DurationValue = 650 [W*h] / 130 [W];
        attribute distance : LengthValue = 6 [km/h] * 2 [h];
        attribute heat = 8 [W/(m^2*K)] * 2 [m^2];
        attribute ratio = width / height;
        attribute noUnit = width ** 0.5;
    }
    part anything;
    requirement impossible {
        subject r;
        require constraint { values.diagonal > 90 [m] }
        require constraint { values.diagonalBySqrt > 90 [m] }
        require constraint { values.area > 90 [m^2] }
        require constraint { values.force > 90 [N] }
        require constraint { values.impulse > 90 [N*s] }
        require constraint { values.endurance > 90 [h] }
        require constraint { values.distance > 90 [km] }
        require constraint { values.heat > 90 [W/K] }
        require constraint { values.ratio > 90 }
    }
    satisfy impossible by anything;
}
~~~
