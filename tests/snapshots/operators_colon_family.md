# META
~~~ini
description=Colon family operators
type=file
~~~
# SOURCE
~~~sysml
: :: :> ::> :>> :=
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/operators_colon_family.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "expected_alt")
        (source "parser")
        (range (start 0 0) (end 0 18))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:5c8abaf5289a7538be869557e305add4f53ce236850a34b9b3fae8c48d4c5b59"))
  (declarations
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
