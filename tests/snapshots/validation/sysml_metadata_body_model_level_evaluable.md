# META
~~~ini
description=KerML 8.3.4.12.2 validateMetadataFeatureBody: every value in a metadata body is model-level evaluable, so it cannot invoke a user calculation
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.3.4.12.2 validateMetadataFeatureBody
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.12.2:validateMetadataFeatureBody
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Metadata {
    private import ScalarValues::*;
    metadata def Review { attribute deadline : Integer; }
    calc def Double { in attribute x : Integer; return r : Integer = x * 2; }
    part def Pump {
        // Conforming: operators and literals are model-level evaluable.
        @Review { deadline = 3 * 2; }
    }
    part def Valve {
        // Violating: a user calculation is not model-level evaluable.
        @Review { deadline = Double(3); }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_metadata_body_model_level_evaluable.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "metadata_body_value_not_model_level_evaluable")
        (source "semantic")
        (range (start 10 29) (end 10 38))
        (related-information
          (related
            (uri "memory://snapshot/sysml_metadata_body_model_level_evaluable.md")
            (range (start 3 4) (end 3 77))
          )
        )
      )
    )
  )
)
~~~
