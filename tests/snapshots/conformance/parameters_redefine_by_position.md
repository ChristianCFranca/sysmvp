# META
~~~ini
description=An owned parameter redefines the inherited parameter at its position, whatever their names, so a parameter left out shifts the ones after it and may swap `in` for `out`
specification=OMG SysML 2.0 (formal/26-03-02), 7.17.2 Action Definitions and Usages: "each of the owned parameters of the specialized action definition must redefine, in order, the parameter at the position of each of the general action definitions. The redefining parameters must have the same direction as the redefined parameters"
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    item def Reading;
    item def Report;
    action def Write { in readings : Reading; out report : Report; }
    action def Same :> Write { in readings; out report; }
    action def OtherNames :> Write { in values : Reading; out text : Report; }
    action def OnlyTheFirst :> Write { in readings; }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    item def Reading;
    item def Report;
    action def Write { in readings : Reading; out report : Report; }
    action def ReportOnly :> Write { out report; }
    action def Unknown :> Write { out other : Report; }
}
~~~
