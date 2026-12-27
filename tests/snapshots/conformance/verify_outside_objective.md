# META
~~~ini
description=A verification case verifies requirements in its objective; `verify` anywhere else says where it belongs
specification=OMG SysML 2.0 (formal/26-03-02), 8.3.24.2 RequirementVerificationMembership, validateRequirementVerificationMembershipOwningType: its owner is a RequirementUsage "that is owned by an ObjectiveMembership"; 8.2.2.24 Verification Cases Textual Notation
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    requirement fastBraking;
    verification def BrakeTest { objective { verify fastBraking; } }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    requirement fastBraking;
    verification def BrakeTest {
        verify fastBraking;
    }
}
~~~
