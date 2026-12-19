# META
~~~ini
description=KerML 8.3.3.3.4 validateFeatureConstantIsVariable: a constant usage must be variable, so its owner must be an occurrence
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.3.3.3.4 validateFeatureConstantIsVariable
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.3.3.4:validateFeatureConstantIsVariable
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Constants {
    private import ScalarValues::*;
    // Conforming: a part definition is an occurrence, so its attribute can vary and be constant.
    part def Sensor {
        constant attribute gain : Real = 2.0;
    }
    // Violating: an attribute definition is not an occurrence, so its attribute cannot vary in
    // time and so cannot be constant.
    attribute def Calibration {
        constant attribute gain : Real = 2.0;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_feature_constant_is_variable.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "constant_feature_not_variable")
        (source "semantic")
        (range (start 9 8) (end 9 45))
      )
    )
  )
)
~~~
