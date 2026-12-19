# META
~~~ini
description=SysML IncludeUseCaseUsage: the included use case resolves in the scope of the including case, so a sibling use case usage is found; SysML 8.3.23 validateIncludeUseCaseUsageReference
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=SysML 8.3.23 validateIncludeUseCaseUsageReference
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.23:validateIncludeUseCaseUsageReference
type=file
~~~
# SOURCE
~~~sysml
package Missions {
    part def Drone;
    use case def Mission {
        subject drone : Drone;
        use case takeOff;
        // Conforming: the included use case is a sibling of the include.
        include takeOff;
    }
    use case flight {
        use case land;
        include land;
    }
    action def Fly;
    use case def Survey {
        action fly : Fly;
        // Violating: the include names an action, not a use case.
        include fly;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_include_use_case_scope.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 16 16) (end 16 19))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_scope.md")
            (range (start 14 8) (end 14 25))
          )
        )
      )
    )
  )
)
~~~
