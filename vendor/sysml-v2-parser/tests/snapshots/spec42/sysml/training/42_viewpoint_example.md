# META
~~~sexpr
(snapshot (type semantic) (description "SysML Training 42 (Views): Viewpoint Example"))
~~~
# SOURCE
~~~sysml
package 'Viewpoint Example' {	
	part def 'Systems Engineer';
	part def 'IV&V';
	
	concern 'system breakdown' {
		doc /* 
		 * To ensure that a system covers all its required capabilities,
		 * it is necessary to understand how it is broken down into
		 * subsystems and components that provide those capabilities.
		 */
		subject;
		stakeholder se : 'Systems Engineer';
		stakeholder ivv : 'IV&V';
	}
	
	concern 'modularity' {
		doc /*
		 * There should be well defined interfaces between the parts of
		 * a system that allow each part to be understood individually,
		 * as well as being part of the whole system.
		 */		 
        subject;
		stakeholder se : 'Systems Engineer';
	}
	
	viewpoint 'system structure perspective' {		
		frame 'system breakdown';
		frame 'modularity';
		
		require constraint {
			doc /*
			 * A system structure view shall show the hierarchical 
			 * part decomposition of a system, starting with a 
			 * specified root part.
			 */
		}
	}
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "42_viewpoint_example.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package 'Viewpoint Example' {
    part def 'Systems Engineer';
    part def 'IV&V';
    concern 'system breakdown' {
        doc
        /* 
		 * To ensure that a system covers all its required capabilities,
		 * it is necessary to understand how it is broken down into
		 * subsystems and components that provide those capabilities.
		 */
        subject;
        stakeholder se : 'Systems Engineer';
        stakeholder ivv : 'IV&V';
    }
    concern 'modularity' {
        doc
        /*
		 * There should be well defined interfaces between the parts of
		 * a system that allow each part to be understood individually,
		 * as well as being part of the whole system.
		 */
        subject;
        stakeholder se : 'Systems Engineer';
    }
    viewpoint 'system structure perspective' {
        frame 'system breakdown';
        frame 'modularity';
        require constraint {
            doc
            /*
			 * A system structure view shall show the hierarchical 
			 * part decomposition of a system, starting with a 
			 * specified root part.
			 */
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 350) (line 12) (column 20) (len 18)) (segments (segment 0 (token "'Systems Engineer'") (name "Systems Engineer") (separator none) (span (offset 350) (line 12) (column 20) (len 18)))))
    (reference r1 (scope relative) (span (offset 390) (line 13) (column 21) (len 6)) (segments (segment 0 (token "'IV&V'") (name "IV&V") (separator none) (span (offset 390) (line 13) (column 21) (len 6)))))
    (reference r2 (scope relative) (span (offset 661) (line 23) (column 20) (len 18)) (segments (segment 0 (token "'Systems Engineer'") (name "Systems Engineer") (separator none) (span (offset 661) (line 23) (column 20) (len 18)))))
    (reference r3 (scope relative) (span (offset 740) (line 27) (column 9) (len 18)) (segments (segment 0 (token "'system breakdown'") (name "system breakdown") (separator none) (span (offset 740) (line 27) (column 9) (len 18)))))
    (reference r4 (scope relative) (span (offset 768) (line 28) (column 9) (len 12)) (segments (segment 0 (token "'modularity'") (name "modularity") (separator none) (span (offset 768) (line 28) (column 9) (len 12)))))
  )
  (root (package (visibility none) (name "Viewpoint Example") (body brace (part-def (name "Systems Engineer") (modifiers) (body semicolon)) (part-def (name "IV&V") (modifiers) (body semicolon)) (concern-usage (name "system breakdown") (short-name none) (visibility none) (abstract false) (individual false) (definition false) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 119) (line 6) (column 9) (len 198)) (normalized "To ensure that a system covers all its required capabilities,\nit is necessary to understand how it is broken down into\nsubsystems and components that provide those capabilities.\n"))) (subject-ref) (stakeholder (declaration (name "se") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (target none)) (stakeholder (declaration (name "ivv") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (target none)))) (concern-usage (name "modularity") (short-name none) (visibility none) (abstract false) (individual false) (definition false) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 435) (line 17) (column 9) (len 184)) (normalized "There should be well defined interfaces between the parts of\na system that allow each part to be understood individually,\nas well as being part of the whole system.\n"))) (subject-ref) (stakeholder (declaration (name "se") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (target none)))) (viewpoint-usage (name "system structure perspective") (short-name none) (typing none) (body brace (frame (concern-keyword false) (reference (ref r3)) (name none) (short-name none) (type none) (body semicolon)) (frame (concern-keyword false) (reference (ref r4)) (name none) (short-name none) (type none) (body semicolon)) (require-constraint (kind require) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 817) (line 31) (column 10) (len 146)) (normalized "A system structure view shall show the hierarchical \npart decomposition of a system, starting with a \nspecified root part.\n"))))))))))
)
~~~
