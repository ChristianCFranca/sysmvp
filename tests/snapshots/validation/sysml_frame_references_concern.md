# META
~~~ini
description=A frame member's reference subsetting names the framed concern, so it must be a concern usage (SysML 8.3.21.6 FramedConcernUsage); framing a requirement is an error
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=FramedConcernUsage::referencedConcern
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.21.6:referencedConcern
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package FrameTargets {
    part def Vehicle;
    requirement def R { subject s : Vehicle; }
    requirement r1 : R;
    concern def C { subject s : Vehicle; }
    concern c1 : C;
    requirement def Good { frame c1; }
    requirement def Bad { frame r1; }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_frame_references_concern.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "framed_concern_invalid_target")
        (source "semantic")
        (range (start 7 32) (end 7 34))
        (related-information
          (related
            (uri "memory://snapshot/sysml_frame_references_concern.md")
            (range (start 3 4) (end 3 23))
          )
        )
      )
    )
  )
)
~~~
