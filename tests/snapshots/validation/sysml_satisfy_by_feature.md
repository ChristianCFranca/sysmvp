# META
~~~ini
description=KerML 8.3.4.8.5 validateFeatureReferenceExpressionReferentIsFeature: the by operand of a satisfy is a feature reference, so it cannot name a definition
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.3.4.8.5 validateFeatureReferenceExpressionReferentIsFeature
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.8.5:validateFeatureReferenceExpressionReferentIsFeature
type=file
~~~
# SOURCE
~~~sysml
package Satisfaction {
    part def Vehicle;
    requirement def MaxMass {
        subject v : Vehicle;
    }
    part context {
        part car : Vehicle;
        requirement mass : MaxMass;
        // Conforming: `by` names a feature.
        satisfy mass by car;
        // Violating: `by` names a definition.
        satisfy mass by Vehicle;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_satisfy_by_feature.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 5 4) (end 12 5))
      )
      (diagnostic
        (severity error)
        (code "feature_reference_referent_not_feature")
        (source "semantic")
        (range (start 11 24) (end 11 31))
        (related-information
          (related
            (uri "memory://snapshot/sysml_satisfy_by_feature.md")
            (range (start 1 4) (end 1 21))
          )
        )
      )
    )
  )
)
~~~
