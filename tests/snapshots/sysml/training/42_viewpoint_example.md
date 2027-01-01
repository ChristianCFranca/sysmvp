# META
~~~ini
description=SysML Training 42 (Views): Viewpoint Example
type=file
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
  (document "memory://snapshot/42_viewpoint_example.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:efc3ad6bfc3ce365aa0226105a0662e01e59fa618016a11074589f9b4d3c1bcd"))
  (declarations
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "modularity")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "There should be well defined interfaces between the parts of\na system that allow each part to be understood individually,\nas well as being part of the whole system.\n"))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "modularity")) (anonymous (kind subject) (ordinal 0))))) (kind subject) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (kind stakeholder) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Systems Engineer")))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "system breakdown")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "To ensure that a system covers all its required capabilities,\nit is necessary to understand how it is broken down into\nsubsystems and components that provide those capabilities.\n"))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "system breakdown")) (anonymous (kind subject) (ordinal 0))))) (kind subject) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (kind stakeholder) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "IV&V")))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (kind stakeholder) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Systems Engineer")))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective"))) (kind viewpoint) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (kind frame) (membership (kind feature) (visibility default)) (effective-identification (name "system breakdown") (short-name absent) (provenance requirement-constraint)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "system breakdown")))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (kind frame) (membership (kind feature) (visibility default)) (effective-identification (name "modularity") (short-name absent) (provenance requirement-constraint)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "modularity")))))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind require-constraint) (ordinal 0))))) (kind require-constraint) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A system structure view shall show the hierarchical \npart decomposition of a system, starting with a \nspecified root part.\n"))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (kind featureTyping) (ordinal 0))
      (authored-target "Systems Engineer")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")))))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (kind featureTyping) (ordinal 0))
      (authored-target "IV&V")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")))))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (kind featureTyping) (ordinal 0))
      (authored-target "Systems Engineer")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")))))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "system breakdown")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "modularity")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "modularity")) (anonymous (kind subject) (ordinal 0))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "system breakdown")) (anonymous (kind subject) (ordinal 0))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind require-constraint) (ordinal 0))))) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")))
      (subtype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")))
      (subtype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se")) (scopes any))
      (subtype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")))
      (subtype (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "modularity")) (anonymous (kind subject) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se")))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")))
      (type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (provenance authored))
      (effective-type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (source direct))
      (supertype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))
      (subtype (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind concern) (name "system breakdown")) (anonymous (kind subject) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv")))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))
      (type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")) (provenance authored))
      (effective-type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")) (source direct))
      (supertype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se")))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))
      (type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (provenance authored))
      (effective-type (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (source direct))
      (supertype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective")))
      (supertype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective")))
      (supertype (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind require-constraint) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system structure perspective")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/42_viewpoint_example.md") (range (start 22 19) (end 22 37)) (probe (position 22 19))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity::se"))) (kind featureTyping) (ordinal 0) (authored-target "Systems Engineer")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")))))
    )
  )
  (query (document "memory://snapshot/42_viewpoint_example.md") (range (start 12 20) (end 12 26)) (probe (position 12 20))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::ivv"))) (kind featureTyping) (ordinal 0) (authored-target "IV&V")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::IV&V")))))
    )
  )
  (query (document "memory://snapshot/42_viewpoint_example.md") (range (start 11 19) (end 11 37)) (probe (position 11 19))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown::se"))) (kind featureTyping) (ordinal 0) (authored-target "Systems Engineer")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::Systems Engineer")))))
    )
  )
  (query (document "memory://snapshot/42_viewpoint_example.md") (range (start 26 8) (end 26 26)) (probe (position 26 8))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "system breakdown")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::system breakdown")))))
    )
  )
  (query (document "memory://snapshot/42_viewpoint_example.md") (range (start 27 8) (end 27 20)) (probe (position 27 8))
    (reference (id (source (node (document "memory://snapshot/42_viewpoint_example.md") (path (named (kind package) (name "Viewpoint Example")) (named (kind viewpoint) (name "system structure perspective")) (anonymous (kind frame) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0) (authored-target "modularity")
      (outcome (status resolved) (target (node (document "memory://snapshot/42_viewpoint_example.md") (qualified-name "Viewpoint Example::modularity")))))
    )
  )
)
~~~
