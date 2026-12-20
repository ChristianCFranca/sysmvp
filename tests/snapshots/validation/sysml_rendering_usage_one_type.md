# META
~~~ini
description=A rendering usage is typed by exactly one rendering definition; every comma-separated type is kept, so two types are an error (SysML 8.3.27 validateRenderingUsageType)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateRenderingUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.27.4:validateRenderingUsageType
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package RenderingTypes {
    rendering def RD1;
    rendering def RD2;
    rendering good : RD1;
    rendering bad : RD1, RD2;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_rendering_usage_one_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 29))
        (related-information
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 1 4) (end 1 22))
          )
          (related
            (uri "memory://snapshot/sysml_rendering_usage_one_type.md")
            (range (start 2 4) (end 2 22))
          )
        )
      )
    )
  )
)
~~~
