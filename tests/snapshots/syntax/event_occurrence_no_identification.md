# META
~~~ini
description=An event occurrence usage written with 'event' references an existing occurrence and declares no name or short name of its own (SysML 2.0 BNF EventOccurrenceUsage); a short name there is refused
type=file
~~~
# SOURCE
~~~sysml
package Events {
    occurrence occ1;
    part client {
        event <e1> occ1;
        event occ1;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/event_occurrence_no_identification.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 2 4) (end 5 5))
      )
      (diagnostic
        (severity error)
        (code "recovered_part_usage_body_element")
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
  (document "memory://snapshot/event_occurrence_no_identification.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 2 4) (end 5 5))
      )
      (diagnostic
        (severity error)
        (code "recovered_part_usage_body_element")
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
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:84bb9c4495f4f9c834d680872b6812bfc2336132bf6e11e639d13e02e5eb701c"))
  (declarations
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::client"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "occ1")))))
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1"))) (kind occurrence) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "occ1")
      (outcome (status resolved) (target (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1")))))
  )
  (relationships
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::client"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::client")))
      (supertype (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1")))
      (subtype (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0)))) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/event_occurrence_no_identification.md") (range (start 4 14) (end 4 18)) (probe (position 4 14))
    (reference (id (source (node (document "memory://snapshot/event_occurrence_no_identification.md") (path (named (kind package) (name "Events")) (named (kind part) (name "client")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "occ1")
      (outcome (status resolved) (target (node (document "memory://snapshot/event_occurrence_no_identification.md") (qualified-name "Events::occ1")))))
    )
  )
)
~~~
