# META
~~~ini
description=SysML 8.3.18.5 validateStateDefinitionStateSubactionKind forbids a StateDefinition from owning more than one StateSubactionMembership of each kind
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.18.5 validateStateDefinitionStateSubactionKind
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.18.5:validateStateDefinitionStateSubactionKind
type=file
~~~
# SOURCE
~~~sysml
package States {
    // Conforming: one subaction membership of each kind.
    state def Good {
        entry action started { }
        do action running { }
        exit action finished { }
    }

    // Invalid: two entry subaction memberships.
    state def Bad {
        entry action started { }
        entry action restarted { }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "state_duplicate_subaction_kind")
        (source "semantic")
        (range (start 11 8) (end 11 34))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "state_duplicate_subaction_kind")
        (source "semantic")
        (range (start 11 8) (end 11 34))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:2ab5cf19eaa913a5ebdeb735abf9dc53e37912f39a6c00ffb63eb84e4fc05f77"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::restarted"))) (kind perform-action) (membership (kind feature) (visibility default) (role entry)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::started"))) (kind perform-action) (membership (kind feature) (visibility default) (role entry)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good"))) (kind state-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::finished"))) (kind perform-action) (membership (kind feature) (visibility default) (role exit)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::running"))) (kind perform-action) (membership (kind feature) (visibility default) (role do)))
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::started"))) (kind perform-action) (membership (kind feature) (visibility default) (role entry)))
  )
  (references
  )
  (relationships
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::restarted"))) (target (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::started"))) (target (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::finished"))) (target (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::running"))) (target (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::started"))) (target (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::restarted")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad::started")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Bad")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::finished")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::running")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good")))
    )
    (declaration (id (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good::started")))
      (featured-by (node (document "memory://snapshot/sysml_state_definition_state_subaction_kind.md") (qualified-name "States::Good")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
)
~~~
