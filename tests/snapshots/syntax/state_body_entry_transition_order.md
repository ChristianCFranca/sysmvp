# META
~~~ini
description=In a state body, 'then s;' is an entry transition right after the entry action or another transition, or a target transition right after a behavior usage (SysML 2.0 BNF StateBodyItem); after a do action it is neither and is refused
type=file
~~~
# SOURCE
~~~sysml
package States {
    state def EntryTransitionAfterDo {
        do action d;
        then b;
        state b;
    }
    state def Valid {
        entry action init;
        then a;
        state a;
        then b;
        state b;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/state_body_entry_transition_order.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_state_body_element")
        (source "parser")
        (range (start 3 8) (end 4 8))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/state_body_entry_transition_order.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_state_body_element")
        (source "parser")
        (range (start 3 8) (end 4 8))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:c428aaab2c703008b72a8d8eee3f9ef0b11a7df3bbdbfe425bf41540726cbfb8"))
  (declarations
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::b"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::d"))) (kind perform-action) (membership (kind feature) (visibility default) (role do)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "a")))))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "b")))))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::init"))) (kind perform-action) (membership (kind feature) (visibility default) (role entry)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0))
      (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a")))))
    (reference (id (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0))
      (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b")))))
  )
  (relationships
    (relationship (kind initialState) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0)))
    (relationship (kind initialState) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::b"))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::d"))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a"))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b"))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::init"))) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::b")))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo::d")))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::EntryTransitionAfterDo")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a")))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b")))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::init")))
      (featured-by (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/state_body_entry_transition_order.md") (range (start 8 13) (end 8 14)) (probe (position 8 13))
    (reference (id (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0) (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::a")))))
    )
  )
  (query (document "memory://snapshot/state_body_entry_transition_order.md") (range (start 10 13) (end 10 14)) (probe (position 10 13))
    (reference (id (source (node (document "memory://snapshot/state_body_entry_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0) (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_entry_transition_order.md") (qualified-name "States::Valid::b")))))
    )
  )
)
~~~
