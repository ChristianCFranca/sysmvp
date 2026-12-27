# META
~~~ini
description=A requirement frames, requires, assumes or verifies an existing usage by any path to it
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.21.1 Requirement Definitions: FramedConcernUsage and RequirementConstraintUsage take an OwnedReferenceSubsetting, which 8.2.2.6.5 defines as a QualifiedName or an OwnedFeatureChain
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    private import ScalarValues::Real;
    part def Vehicle { attribute speed : Real; }
    concern def Safety { subject vehicle : Vehicle; }
    concern group { subject vehicle : Vehicle; concern braking : Safety; }
    part limits { constraint positive { 1 > 0 } }
    requirement need {
        subject vehicle : Vehicle;
        frame group.braking;
        assume limits.positive;
        require limits.positive;
    }
    requirement same { subject vehicle : Vehicle; frame group::braking; }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    part def Vehicle;
    concern group { subject vehicle : Vehicle; }
    requirement need { subject vehicle : Vehicle; frame group.parking; }
}
~~~
