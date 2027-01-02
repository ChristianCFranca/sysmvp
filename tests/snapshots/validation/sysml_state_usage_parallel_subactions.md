# META
~~~ini
description=SysML 8.3.18.6 validateStateUsageParallelSubactions forbids the nestedActions of a parallel StateUsage from having incoming or outgoing transitions
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.18.6 validateStateUsageParallelSubactions
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.18.6:validateStateUsageParallelSubactions
type=file
~~~
# SOURCE
~~~sysml
package States {
    part def Holder {
        // Conforming: a parallel state whose substates carry no transitions.
        state good parallel {
            state left;
            state right;
        }

        // Invalid: a parallel state whose substates are joined by a transition.
        state bad parallel {
            state left;
            state right;
            transition first left then right;
        }

        // Invalid: a target transition written after a substate is a transition from it.
        state badTarget parallel {
            state left;
            then right;
            state right;
        }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_usage_parallel_subactions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 12 12) (end 12 45))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 18 12) (end 18 23))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_usage_parallel_subactions.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 12 12) (end 12 45))
      )
      (diagnostic
        (severity error)
        (code "parallel_state_substate_transition")
        (source "semantic")
        (range (start 18 12) (end 18 23))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:d10d03e46bfb8c8553eb6d05b1f2b5f1881bf1afa9cb8756250b2f5e8e7dd525"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad"))) (kind state) (membership (kind feature) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transition) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (transitionSource (reference "left")) (transitionTarget (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (succession (reference "left")) (succession (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (kind ref) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget"))) (kind state) (membership (kind feature) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "right")))))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good"))) (kind state) (membership (kind feature) (visibility default)) (facts (modifiers parallel)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::left"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::right"))) (kind state) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0))
      (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right")))))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0))
      (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right")))))
  )
  (relationships
    (relationship (kind transitionSource) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0)))
    (relationship (kind transitionTarget) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind initialState) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::left"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::left"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::right"))) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::left")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good::right")))
      (featured-by (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::good")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (range (start 12 29) (end 12 33)) (probe (position 12 29))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionSource) (ordinal 0) (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (range (start 12 39) (end 12 44)) (probe (position 12 39))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (range (start 12 29) (end 12 33)) (probe (position 12 29))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "left")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::left")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (range (start 12 39) (end 12 44)) (probe (position 12 39))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "bad")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::bad::right")))))
    )
  )
  (query (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (range (start 18 17) (end 18 22)) (probe (position 18 17))
    (reference (id (source (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (path (named (kind package) (name "States")) (named (kind part-def) (name "Holder")) (named (kind state) (name "badTarget")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0) (authored-target "right")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_state_usage_parallel_subactions.md") (qualified-name "States::Holder::badTarget::right")))))
    )
  )
)
~~~
