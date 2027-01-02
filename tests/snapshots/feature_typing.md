# META
~~~ini
description=Feature with type annotation
type=file
~~~
# SOURCE
~~~sysml
feature x : Integer;
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/feature_typing.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 0 12) (end 0 19))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:bc5e4ec1a23ef9afbb60aca9b5d42cd25147a756cc6920716e17153512356f68"))
  (declarations
    (declaration (id (node (document "memory://snapshot/feature_typing.md") (qualified-name "x"))) (kind kerml-feature) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Integer")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/feature_typing.md") (qualified-name "x"))) (kind featureTyping) (ordinal 0))
      (authored-target "Integer")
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
  (query (document "memory://snapshot/feature_typing.md") (range (start 0 12) (end 0 19)) (probe (position 0 12))
    (reference (id (source (node (document "memory://snapshot/feature_typing.md") (qualified-name "x"))) (kind featureTyping) (ordinal 0) (authored-target "Integer")
      (outcome (status unresolved)))
    )
  )
)
~~~
