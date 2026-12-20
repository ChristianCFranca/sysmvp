# META
~~~ini
description=The target of verify in a verification objective must be a requirement (SysML 8.3.23 RequirementVerificationMembership); verifying a part is an error
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=validateRequirementUsageType_
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.21.4:validateRequirementUsageType
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package VerifyTargets {
    part p;
    requirement def R;
    requirement r : R;
    verification def Good { objective { verify r; } }
    verification def Bad { objective { verify p; } }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_verify_targets_requirement.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "verified_requirement_invalid_target")
        (source "semantic")
        (range (start 5 46) (end 5 47))
        (related-information
          (related
            (uri "memory://snapshot/sysml_verify_targets_requirement.md")
            (range (start 1 4) (end 1 11))
          )
        )
      )
    )
  )
)
~~~
