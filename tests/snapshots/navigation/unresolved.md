# META
~~~ini
description=Unresolved navigation remains an explicit outcome
type=file
~~~
# SOURCE
~~~sysml
package P {
    part engine : MissingEngine;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/unresolved.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 1 18) (end 1 31))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:b8c854a4310128d440923e455f288882059293020df7050d2eb0a103cbb08b33"))
  (declarations
    (declaration (id (node (document "memory://snapshot/unresolved.md") (qualified-name "P"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unresolved.md") (qualified-name "P::engine"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MissingEngine")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/unresolved.md") (qualified-name "P::engine"))) (kind featureTyping) (ordinal 0))
      (authored-target "MissingEngine")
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
  (query (document "memory://snapshot/unresolved.md") (range (start 1 18) (end 1 31)) (probe (position 1 18))
    (reference (id (source (node (document "memory://snapshot/unresolved.md") (qualified-name "P::engine"))) (kind featureTyping) (ordinal 0) (authored-target "MissingEngine")
      (outcome (status unresolved)))
    )
  )
)
~~~
