# META
~~~ini
description=SysML 7.17.3 allows only annotations in a control node body. A parameter there is the warning control_node_body_parameter, because the OMG ControlNodeTest example declares `in`/`out` parameters in a fork body; any other member is the error control_node_body_not_annotation; documentation is allowed
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=7.17.3 control node body; see docs/spec-interpretations.md S4-095
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package ControlNodeBodies {
    action def Flow {
        action a1 { out x; }
        then f;
        fork f {
            doc /* Splits the item. */
            in x;
            out y;
        }
        then a2;
        action a2 { in y; }
        flow a1.x to f.x;
        flow f.y to a2.y;
    }
    action def Nested {
        action a1;
        then j;
        join j {
            action inner;
        }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/control_node_body_parameter.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "control_node_body_parameter")
        (source "semantic")
        (range (start 6 12) (end 6 17))
      )
      (diagnostic
        (severity warning)
        (code "control_node_body_parameter")
        (source "semantic")
        (range (start 7 12) (end 7 18))
      )
      (diagnostic
        (severity error)
        (code "control_node_body_not_annotation")
        (source "semantic")
        (range (start 18 12) (end 18 25))
      )
    )
  )
)
~~~
