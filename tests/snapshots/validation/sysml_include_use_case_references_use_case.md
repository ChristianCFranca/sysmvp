# META
~~~ini
description=The reference subsetting of a declared include use case must name a use case (SysML 8.3.25.4 validateIncludeUseCaseUsageReference)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateIncludeUseCaseUsageReference
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.25.4:validateIncludeUseCaseUsageReference
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package IncludeTargets {
    part p;
    use case u;
    use case def U {
        include use case good references u;
        include use case bad references p;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_include_use_case_references_use_case.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "incompatible_subset_redefine_kind")
        (source "semantic")
        (range (start 5 40) (end 5 41))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_references_use_case.md")
            (range (start 1 4) (end 1 11))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 5 40) (end 5 41))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_references_use_case.md")
            (range (start 1 4) (end 1 11))
          )
        )
      )
    )
  )
)
~~~
