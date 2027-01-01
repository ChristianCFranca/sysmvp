# META
~~~ini
description=Fuzz: individual usage with direction prefix preserves 'individual' keyword
type=file
~~~
# SOURCE
~~~sysml
in individual it;
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/fuzz_individual_direction_prefix.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:5142e8dc33c8ec5439747f4793e71880b8b83dc395828d792b0c664b257d36b6"))
  (declarations
    (declaration (id (node (document "memory://snapshot/fuzz_individual_direction_prefix.md") (qualified-name "it"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers individual) (direction in)))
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
