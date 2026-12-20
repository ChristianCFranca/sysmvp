# META
~~~ini
description=A flow usage with a declaration (a name, a type or a payload) writes its endpoints with 'from' (SysML 2.0 BNF FlowDeclaration: UsageDeclaration ... ( 'from' FlowEndMember 'to' FlowEndMember )?); the 'end to end' shorthand belongs only to the declaration-free alternative
type=file
~~~
# SOURCE
~~~sysml
package Flows {
    action def Act {
        action a { out item x; }
        action b { in item x; }
        flow f a.x to b.x;
    }
    action def Valid {
        action a { out item x; }
        action b { in item x; }
        flow f from a.x to b.x;
        flow a.x to b.x;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/flow_declaration_needs_from.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_action_body_element")
        (source "parser")
        (range (start 4 8) (end 5 4))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/flow_declaration_needs_from.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_action_body_element")
        (source "parser")
        (range (start 4 8) (end 5 4))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:d276cc064e4f3b6f97e878eef644d124ae8ee049bf33eb29b7a88e0d292dcd65"))
  (declarations
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act"))) (kind action-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a::x"))) (kind item) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b::x"))) (kind item) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid"))) (kind action-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "a::x")) (flowTarget (reference "b::x")))))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x"))) (kind item) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x"))) (kind item) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "a::x")) (flowTarget (reference "b::x")))))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowSource) (ordinal 0))
      (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x")))))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowTarget) (ordinal 0))
      (authored-target "b::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x")))))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowSource) (ordinal 0))
      (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x")))))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowTarget) (ordinal 0))
      (authored-target "b::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a::x"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b::x"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a::x")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::a")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b::x")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Act::b")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)))))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0)) (anonymous (kind flow-end) (ordinal 1)))))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x")))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f")))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (named (kind flow) (name "f")) (anonymous (kind flow-end) (ordinal 1)))))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/flow_declaration_needs_from.md") (range (start 10 13) (end 10 16)) (probe (position 10 13))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowSource) (ordinal 0) (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x")))))
    )
  )
  (query (document "memory://snapshot/flow_declaration_needs_from.md") (range (start 10 20) (end 10 23)) (probe (position 10 20))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (path (named (kind package) (name "Flows")) (named (kind action-def) (name "Valid")) (anonymous (kind flow) (ordinal 0))))) (kind flowTarget) (ordinal 0) (authored-target "b::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x")))))
    )
  )
  (query (document "memory://snapshot/flow_declaration_needs_from.md") (range (start 9 20) (end 9 23)) (probe (position 9 20))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowSource) (ordinal 0) (authored-target "a::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::a::x")))))
    )
  )
  (query (document "memory://snapshot/flow_declaration_needs_from.md") (range (start 9 27) (end 9 30)) (probe (position 9 27))
    (reference (id (source (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::f"))) (kind flowTarget) (ordinal 0) (authored-target "b::x")
      (outcome (status resolved) (target (node (document "memory://snapshot/flow_declaration_needs_from.md") (qualified-name "Flows::Valid::b::x")))))
    )
  )
)
~~~
