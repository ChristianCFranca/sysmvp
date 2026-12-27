# META
~~~ini
description=An asserted constraint takes its expression from the definition that types it and its parameters from its own bindings; values that contradict the assertion are a warning, where they are given
specification=OMG SysML 2.0 (formal/26-03-02), 7.20.3 Assert Constraint Usages: "an assert constraint usage asserts that it must evaluate to true at all times", and with `not` that it must evaluate to false
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    private import ScalarValues::*;
    constraint def AtMost { in value : Real; in limit : Real; value <= limit }
    part light { attribute load : Real = 2; assert constraint : AtMost { in value = load; in limit = 3; } }
    part heavy { attribute load : Real = 4; assert not constraint : AtMost { in value = load; in limit = 3; } }
    part open { attribute load : Real; assert constraint : AtMost { in value = load; in limit = 3; } }
    part named { attribute load : Real = 4; constraint possible : AtMost { in value = load; in limit = 3; } }
    part denied { attribute load : Real = 4; assert not constraint { load <= 3 } }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import ScalarValues::*;
    constraint def AtMost { in value : Real; in limit : Real; value <= limit }
    part heavy { attribute load : Real = 4; assert constraint : AtMost { in value = load; in limit = 3; } }
    part light { attribute load : Real = 2; assert not constraint : AtMost { in value = load; in limit = 3; } }
    part def Pump {
        attribute load : Real default 2;
        assert constraint limited : AtMost { in value = load; in limit = 3; }
    }
    part pump : Pump;
    part busyPump : Pump { :>> load = 4; }
    part busierPump :> busyPump;
    part denied { attribute load : Real = 2; assert not constraint { load <= 3 } }
}
~~~
