# META
~~~ini
description=A return parameter is any usage with its keyword, not only a bare name
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.19 Calculations Textual Notation: ReturnParameterMember = MemberPrefix? "return" ownedRelatedElement += UsageElement
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    private import ScalarValues::Real;
    item def Report;
    part def Pump;
    calc def Score { in cost : Real; return result : Real; }
    calc def Better :> Score { in cost; return attribute :>> result : Real = cost; }
    calc def Write { return item report : Report; }
    calc def Choose { in part candidate : Pump; return part chosen : Pump = candidate; }
    calc def Plain { in cost : Real; return ref chosen : Real = cost; }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import ScalarValues::Real;
    calc def Score { return part score : Real; }
    calc def Text { return item text : Real; }
}
~~~
