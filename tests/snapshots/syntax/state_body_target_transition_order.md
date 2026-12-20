# META
~~~ini
description=In a state body, a target transition without a source ('accept s then t;') follows a behavior usage or another target transition (SysML 2.0 BNF StateBodyItem: BehaviorUsageMember TargetTransitionUsageMember*); one that opens the body is refused
type=file
~~~
# SOURCE
~~~sysml
package States {
    item def Sig;
    state def TargetTransitionFirst {
        accept sig : Sig then b;
        state b;
    }
    state def Valid {
        entry action init;
        then a;
        state a;
        accept sig : Sig then b;
        then a;
        state b;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/state_body_target_transition_order.md"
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
  (document "memory://snapshot/state_body_target_transition_order.md"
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
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:f3072365212f6288dd27f43579336473779eb4f19c67be132bff9e4429d24654"))
  (declarations
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst::b"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "a")))))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (kind transition) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (transitionTarget (reference "b")))))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initial-state) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (initialState (reference "a")))))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (succession (reference "b")))))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (kind ref) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0))))) (kind accept-action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction inout)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Sig") (direction inout)))))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (named (kind parameter) (name "sig"))))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b"))) (kind state) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::init"))) (kind perform-action) (membership (kind feature) (visibility default) (role entry)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0))
      (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a")))))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0))
      (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a")))))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0))
      (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b")))))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b")))))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Sig")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")))))
  )
  (relationships
    (relationship (kind initialState) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0)))
    (relationship (kind initialState) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0)))
    (relationship (kind transitionTarget) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (direction inout) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst::b"))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind transitionSource) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (named (kind parameter) (name "sig"))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (named (kind parameter) (name "sig"))))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a"))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b"))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::init"))) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")))
      (subtype (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst::b")))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::TargetTransitionFirst")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind ref) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)))))
      (type (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")) (provenance authored))
      (effective-type (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")) (source direct))
      (supertype (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")) (scopes any))
      (subtype (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (named (kind parameter) (name "sig")))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (named (kind parameter) (name "sig")))))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")) (source inherited) (from (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")) (scopes any))
      (supertype (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a")))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b")))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
    (declaration (id (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::init")))
      (featured-by (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/state_body_target_transition_order.md") (range (start 8 13) (end 8 14)) (probe (position 8 13))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 0))))) (kind initialState) (ordinal 0) (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a")))))
    )
  )
  (query (document "memory://snapshot/state_body_target_transition_order.md") (range (start 11 13) (end 11 14)) (probe (position 11 13))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind initial-state) (ordinal 1))))) (kind initialState) (ordinal 0) (authored-target "a")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::a")))))
    )
  )
  (query (document "memory://snapshot/state_body_target_transition_order.md") (range (start 10 30) (end 10 31)) (probe (position 10 30))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0))))) (kind transitionTarget) (ordinal 0) (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b")))))
    )
  )
  (query (document "memory://snapshot/state_body_target_transition_order.md") (range (start 10 30) (end 10 31)) (probe (position 10 30))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "b")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Valid::b")))))
    )
  )
  (query (document "memory://snapshot/state_body_target_transition_order.md") (range (start 10 21) (end 10 24)) (probe (position 10 21))
    (reference (id (source (node (document "memory://snapshot/state_body_target_transition_order.md") (path (named (kind package) (name "States")) (named (kind state-def) (name "Valid")) (anonymous (kind transition) (ordinal 0)) (anonymous (kind accept-action) (ordinal 0)) (anonymous (kind parameter) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Sig")
      (outcome (status resolved) (target (node (document "memory://snapshot/state_body_target_transition_order.md") (qualified-name "States::Sig")))))
    )
  )
)
~~~
