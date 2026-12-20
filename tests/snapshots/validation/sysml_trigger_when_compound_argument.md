# META
~~~ini
description=A when trigger's argument must be Boolean also when it is an operator expression: a comparison is accepted, arithmetic over a Real is an error (SysML 8.3.17.17 validateTriggerInvocationExpressionWhenArgument)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateTriggerInvocationExpressionWhenArgument
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.17.17:validateTriggerInvocationExpressionWhenArgument
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package WhenArguments {
    private import ScalarValues::*;
    action def Good {
        in level : Real;
        accept when level > 1.0;
    }
    action def Bad {
        in level : Real;
        accept when level + 1.0;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_trigger_when_compound_argument.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "trigger_when_argument_not_boolean")
        (source "semantic")
        (range (start 8 8) (end 8 32))
      )
    )
  )
)
~~~
