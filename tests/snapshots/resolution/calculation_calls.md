# META
~~~ini
description=A call applies a calculation of the model to its arguments, by position or by name, so what depends on it has a value; a call that lacks an argument or repeats itself has none
specification=KerML 1.0 (formal/2025-09-01), 8.3.4.8.8 InvocationExpression: "the result of the InvocationExpression is the result of the invoked Function"; OMG SysML 2.0, 7.17.2: inherited parameters are ordered after any owned parameters
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## model.sysml
~~~sysml
package Calls {
    private import ScalarValues::*;
    private import ISQ::*;
    private import SI::*;
    calc def Twice { in x : Real; return : Real = 2 * x; }
    calc def Scale { in x : Real; in factor : Real default 10; return : Real; x * factor }
    calc def Four { in x : Real; attribute half : Real = Twice(x); return result : Real = Twice(half); }
    calc def SameScale :> Scale { in y : Real; }
    calc def Endless { in n : Real; return : Real = n * Endless(n - 1); }
    part def Engine { attribute mass : MassValue; }
    calc def Loaded { in engine : Engine; in extra : MassValue; return : MassValue = engine.mass * 2 + extra; }
    part small : Engine { :>> mass = 3 [kg]; }
    part def Values { attribute base : Real default 1; attribute doubled : Real = Twice(base); }
    part five : Values { :>> base = 5; }
    part results {
        attribute byPosition : Real = Twice(2);
        attribute byName : Real = Scale(factor = 3, x = 2);
        attribute byDefault : Real = Scale(4);
        attribute nested : Real = Twice(Twice(2));
        attribute inside : Real = Four(2);
        attribute inherited : Real = SameScale(4, 5);
        attribute ofPart : MassValue = Loaded(small, 500 [g]);
        attribute endless : Real = Endless(3);
    }
    requirement impossible {
        subject r;
        require constraint { results.byPosition == 0 }
        require constraint { results.byName == 0 }
        require constraint { results.byDefault == 0 }
        require constraint { results.nested == 0 }
        require constraint { results.inside == 0 }
        require constraint { results.inherited == 0 }
        require constraint { results.ofPart == 0 [kg] }
        require constraint { five.doubled == 0 }
    }
    requirement unknown { subject r; require constraint { results.endless == 0 } }
    part anything;
    satisfy impossible by anything;
    satisfy unknown by anything;
}
~~~
