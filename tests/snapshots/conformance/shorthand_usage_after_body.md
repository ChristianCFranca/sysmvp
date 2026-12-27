# META
~~~ini
description=A body ends its usage, so a `:>>` on the next line declares another member of the owner; the redefinition is then judged there
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.6.2 Usages: Usage = UsageDeclaration UsageCompletion, so the specializations come before the body and the body ends the usage; 8.2.2.6.3 Reference Usages: a DefaultReferenceUsage may start with its specialization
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
    part def Engine { attribute power : Real; }
    item def Cargo { attribute mass : Real; }
    part def Truck {
        part engine : Engine;
        item cargo : Cargo;
        part cabin;
        part trailer;
        attribute age : Real;
        connection hitch connect cabin to trailer;
    }
    part truck : Truck {
        part :>> engine { :>> power = 300.0; }
        :>> age = 5.0;
        item :>> cargo { :>> mass = 1200.0; }
        :>> cabin;
        connection :>> hitch connect cabin to trailer { doc /* The coupling. */ }
        :>> trailer;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import ScalarValues::Real;
    part def Engine { attribute power : Real; }
    part def Truck { part engine : Engine; }
    part truck : Truck {
        part motor { attribute heat : Real; }
        :>> power = 300.0;
    }
}
~~~
