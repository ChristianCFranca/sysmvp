# META
~~~ini
description=Duplicate qualified names retain source-document identities
type=multi
~~~
# SOURCE
## alpha.sysml
~~~sysml
package P {
    part def Engine;
}
~~~
## beta.sysml
~~~sysml
package P {
    part def Engine;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/alpha.sysml"
    (diagnostics
    )
  )
  (document "memory://snapshot/beta.sysml"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "duplicate_root_package")
        (source "semantic")
        (range (start 0 0) (end 2 1))
        (related-information
          (related
            (uri "memory://snapshot/alpha.sysml")
            (range (start 0 0) (end 2 1))
          )
        )
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:355f58cc4dd13b2a48acecb36f22a415fb5de8a7437d1339bca3f670395099e8"))
  (declarations
    (declaration (id (node (document "memory://snapshot/alpha.sysml") (qualified-name "P"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/alpha.sysml") (qualified-name "P::Engine"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/beta.sysml") (qualified-name "P"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/beta.sysml") (qualified-name "P::Engine"))) (kind part-def) (membership (kind owning) (visibility default)))
  )
  (references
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
)
~~~
