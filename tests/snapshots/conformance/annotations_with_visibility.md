# META
~~~ini
description=Every member of a body may state its visibility, a comment or a metadata annotation included; the body of a dependency, an import or an alias only holds annotations, which take none
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.6.1 Definitions: DefinitionMember = MemberPrefix DefinitionElement, where DefinitionElement includes AnnotatingElement; 8.2.2.5.2 Package Elements: PackageMember = MemberPrefix; 8.2.2.3 Dependencies: RelationshipBody holds an OwnedAnnotation, which has no MemberPrefix
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    metadata def Reviewed;
    private doc /* A private note on the package. */
    part def Vehicle {
        private doc /* An internal note. */
        protected comment Origin /* Where the design comes from. */
        public rep language "text" /* free text */
        private metadata Reviewed;
        private @Reviewed;
    }
    part vehicle : Vehicle { private doc /* About this one. */ }
    action drive { private doc /* About the action. */ }
    state def Moving { private doc /* About the state. */ }
    requirement def Limit { private comment /* About the limit. */ }
    constraint def Rule { private doc /* About the rule. */ true }
    view def Overview { private doc /* About the view. */ }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    part vehicle;
    part engine;
    dependency from vehicle to engine { private doc /* Not a membership. */ }
}
~~~
