# META
~~~ini
description=String literals and unrestricted names
type=file
~~~
# SOURCE
~~~sysml
"hello" 'world name' "with\nescapes"
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/string_and_names.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "expected_alt")
        (source "parser")
        (range (start 0 0) (end 0 36))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:527728ad043bba32093e97f00e5845064a8b70c24c5e001276a709f64c75ba94"))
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
