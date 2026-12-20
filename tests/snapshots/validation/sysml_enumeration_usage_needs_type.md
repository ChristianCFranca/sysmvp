# META
~~~ini
description=An enum usage must be typed by exactly one enumeration definition, and no library default supplies one, so an enum usage with no type and no value is an error (SysML 8.3.6 validateEnumerationUsageType)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateEnumerationUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.6:validateEnumerationUsageType
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package EnumerationTypes {
    enum def Color { red; green; }
    enum good : Color;
    enum valued = Color::red;
    enum bad;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_enumeration_usage_needs_type.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 4 4) (end 4 13))
      )
    )
  )
)
~~~
