# META
~~~ini
description=Empty member (bare semicolon) at file level
type=file
~~~
# SOURCE
~~~sysml
; in v : SpeedVal
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/empty_member_at_file_level.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "expected_alt")
        (source "parser")
        (range (start 0 2) (end 0 17))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:e90a400abdac75bb59f02f5facb2d1ed81ddc16d896962700e5ea1b68a0c21ee"))
  (declarations
    (declaration (id (node (document "memory://snapshot/empty_member_at_file_level.md") (path (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)))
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
