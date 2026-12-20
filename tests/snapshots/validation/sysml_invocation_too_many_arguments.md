# META
~~~ini
description=Every argument of an invocation redefines one input parameter of the invoked calculation, so more arguments than input parameters is an error (KerML 8.3.4.8.8 validateInvocationExpressionParameterRedefinition); a calculation that specializes another is not counted
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateInvocationExpressionParameterRedefinition
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.8.8:validateInvocationExpressionParameterRedefinition
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package InvocationArity {
    private import ScalarValues::*;
    calc def F { in x : Integer; in y : Integer; return r : Integer = x + y; }
    calc def G :> F;
    part def H {
        attribute ok : Integer = F(1, 2);
        attribute inherited : Integer = G(1, 2);
        attribute bad : Integer = F(1, 2, 3);
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_invocation_too_many_arguments.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invocation_too_many_arguments")
        (source "semantic")
        (range (start 7 34) (end 7 44))
        (related-information
          (related
            (uri "memory://snapshot/sysml_invocation_too_many_arguments.md")
            (range (start 2 4) (end 2 78))
          )
        )
      )
    )
  )
)
~~~
