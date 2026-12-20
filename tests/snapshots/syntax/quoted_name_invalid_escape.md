# META
~~~ini
description=A quoted name admits only the escapes \' \" \b \f \t \n \\ (SysML 2.0 8.2.2.1.2 Names, KerML 8.2.2.1.2); any other backslash escape is malformed and the name is refused
type=file
~~~
# SOURCE
~~~sysml
package Names {
    part def 'a\qb';
    part def 'a\nb';
    part def 'a\\b';
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/quoted_name_invalid_escape.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_name_escape")
        (source "parser")
        (range (start 1 13) (end 1 19))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/quoted_name_invalid_escape.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_name_escape")
        (source "parser")
        (range (start 1 13) (end 1 19))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:aeb403c430a5a2af80d6e34dcfe2448c83a75867b728cf293260e459c787dc74"))
  (declarations
    (declaration (id (node (document "memory://snapshot/quoted_name_invalid_escape.md") (qualified-name "Names"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/quoted_name_invalid_escape.md") (path (named (kind package) (name "Names")) (malformed-name (kind part-def) (ordinal 0))))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/quoted_name_invalid_escape.md") (qualified-name "Names::a\\\\b"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/quoted_name_invalid_escape.md") (qualified-name "Names::a\\nb"))) (kind part-def) (membership (kind owning) (visibility default)))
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
