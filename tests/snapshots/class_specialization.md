# META
~~~ini
description=Class with specialization
type=file
~~~
# SOURCE
~~~sysml
class B :> A { }
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/class_specialization.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "unresolved_specializes_reference")
        (source "semantic")
        (range (start 0 11) (end 0 12))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:c4e1a682bb41c3240b9a4093e7d0df986c6767f97d7d156c4ecbbde4d224b1f1"))
  (declarations
    (declaration (id (node (document "memory://snapshot/class_specialization.md") (qualified-name "B"))) (kind class-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "A")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/class_specialization.md") (qualified-name "B"))) (kind specialization) (ordinal 0))
      (authored-target "A")
      (outcome (status unresolved)))
  )
  (relationships
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/class_specialization.md") (range (start 0 11) (end 0 12)) (probe (position 0 11))
    (reference (id (source (node (document "memory://snapshot/class_specialization.md") (qualified-name "B"))) (kind specialization) (ordinal 0) (authored-target "A")
      (outcome (status unresolved)))
    )
  )
)
~~~
