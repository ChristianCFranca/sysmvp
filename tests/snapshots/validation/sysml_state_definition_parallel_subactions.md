# META
~~~ini
description=SysML 8.3.18.5 validateStateDefinitionParallelSubactions forbids the ownedActions of a parallel StateDefinition from having incoming or outgoing transitions
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.18.5 validateStateDefinitionParallelSubactions
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.18.5:validateStateDefinitionParallelSubactions
type=file
~~~
# SOURCE
~~~sysml
package States {
    // Conforming: a parallel state definition whose substates carry no transitions.
    state def Good parallel {
        state left;
        state right;
    }

    // Invalid: a parallel state definition whose substates are joined by a transition.
    state def Bad parallel {
        state left;
        state right;
        transition first left then right;
    }

    // Invalid: a target transition written after a substate is a transition from it.
    state def BadTarget parallel {
        state left;
        then right;
        state right;
    }

    // Invalid: the entry transition gives the entry action an outgoing transition.
    state def BadEntry parallel {
        entry;
        then left;
        state left;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_definition_parallel_subactions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 11 8) (end 11 41))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 17 8) (end 17 19))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 24 8) (end 24 18))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_definition_parallel_subactions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 11 8) (end 11 41))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 17 8) (end 17 19))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 24 8) (end 24 18))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:9d363e319fc6db7d45e01433a841ca09aa18cf62af31ff03f64c93e618a2c2ad"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad"))) (kind state-def) (membership (kind owning) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transition) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (transitionSource (reference "left")) (transitionTarget (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (succession (reference "left")) (succession (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (kind ref) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry"))) (kind state-def) (membership (kind owning) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind entry-action-binding) (ordinal 0))))) (kind entry-action-binding) (membership (kind feature) (visibility default) (role entry)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "left")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget"))) (kind state-def) (membership (kind owning) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good"))) (kind state-def) (membership (kind owning) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::right"))) (kind state) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0))
      (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0))
      (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right")))))
  )
  (relationships
    (relationship (kind transitionSource) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0)))
    (relationship (kind transitionTarget) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind initialState) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0)))
    (relationship (kind initialState) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind entry-action-binding) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::left"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::left"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::right"))) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind entry-action-binding) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Good")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 11 25) (end 11 29)) (probe (position 11 25))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0) (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 11 35) (end 11 40)) (probe (position 11 35))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 11 25) (end 11 29)) (probe (position 11 25))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::left")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 11 35) (end 11 40)) (probe (position 11 35))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::Bad::right")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 24 13) (end 24 17)) (probe (position 24 13))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadEntry")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0) (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadEntry::left")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (range (start 17 13) (end 17 18)) (probe (position 17 13))
    (reference (id (source (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "BadTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_definition_parallel_subactions.md") (qualified-name "States::BadTarget::right")))))
    )
  )
)
~~~
