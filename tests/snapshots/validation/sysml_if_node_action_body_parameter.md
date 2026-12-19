# META
~~~ini
description=SysML BNF IfNode: a branch may be an ActionBodyParameter with the action keyword and a declaration
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=SysML 8.2.2.17.3 IfNode
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.2.2.17.3:IfNode
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Control {
    private import ScalarValues::*;
    action def Regulate {
        in attribute level : Real;
        // Conforming: an `if` branch written as a named action body parameter.
        if level < 10.0 action open { }
        else action close { }
        if level > 20.0 { }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_if_node_action_body_parameter.md"
    (diagnostics
    )
  )
)
~~~
