# META
~~~ini
description=The shorthand `allocate` takes `a to b`, named ends on either side, or the parenthesized form, always with exactly two ends
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.15 Allocations Textual Notation: AllocateKeyword ConnectorPart, where ConnectorPart is BinaryConnectorPart or NaryConnectorPart and a ConnectorEnd may declare a name; 7.15.2: "allocation definitions and usages are always binary, having exactly two end features, even if abstract"
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## definitions.sysml
~~~sysml
package Definitions {
    part def Logical { part braking; part steering; }
    part def Physical { part brake; part wheel; }
}
~~~
## valid.sysml
~~~sysml
package Valid {
    private import Definitions::*;
    allocation def Realization {
        end part function;
        end part carrier;
    }
    part def Design {
        part logic : Logical;
        part body : Physical;
        allocate logic.braking to body.brake;
        allocate function ::> logic.braking to body.brake;
        allocate logic.braking to carrier ::> body.brake;
        allocate function ::> logic.braking to carrier ::> body.brake;
        allocate (logic.braking, body.brake);
        allocate (function ::> logic.steering, carrier ::> body.wheel);
        allocation pair allocate (logic.steering, body.wheel);
        allocation typed : Realization allocate logic.steering to body.wheel;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import Definitions::*;
    abstract allocation def ThreeEnds {
        end part function;
        end part carrier;
        end part witness;
    }
    part def Design {
        part logic : Logical;
        part body : Physical;
        allocation three allocate (logic.braking, logic.steering, body.brake);
        allocate (logic.braking, body.brake, body.wheel);
    }
}
~~~
