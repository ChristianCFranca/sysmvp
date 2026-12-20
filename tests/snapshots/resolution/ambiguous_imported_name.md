# META
~~~ini
description=A simple name supplied only by two wildcard imports of one scope stays ambiguous and reports the ambiguous_imported_name warning; the OMG pilot takes the first import. A name two general types both supply is still the ambiguous_reference error, and an owned member shadows the imports
type=file
~~~
# SOURCE
~~~sysml
package Ambiguity {
    package A { part def Motor; }
    package B { part def Motor; }
    package ByImports {
        private import A::*;
        private import B::*;
        part m : Motor;
    }
    package Shadowed {
        private import A::*;
        private import B::*;
        part def Motor;
        part m : Motor;
    }
    part def Left { part wheel; }
    part def Right { part wheel; }
    part def Both :> Left, Right {
        part w :> wheel;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/ambiguous_imported_name.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "ambiguous_imported_name")
        (source "semantic")
        (range (start 6 17) (end 6 22))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 1 16) (end 1 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 2 16) (end 2 31))
          )
        )
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 14 20) (end 14 31))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 15 21) (end 15 32))
      )
      (diagnostic
        (severity error)
        (code "duplicate_namespace_member")
        (source "semantic")
        (range (start 16 4) (end 18 5))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 14 20) (end 14 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 15 21) (end 15 32))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "ambiguous_reference")
        (source "semantic")
        (range (start 17 18) (end 17 23))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 14 20) (end 14 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 15 21) (end 15 32))
          )
        )
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/ambiguous_imported_name.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "ambiguous_imported_name")
        (source "semantic")
        (range (start 6 17) (end 6 22))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 1 16) (end 1 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 2 16) (end 2 31))
          )
        )
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 14 20) (end 14 31))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 15 21) (end 15 32))
      )
      (diagnostic
        (severity error)
        (code "duplicate_namespace_member")
        (source "semantic")
        (range (start 16 4) (end 18 5))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 14 20) (end 14 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 15 21) (end 15 32))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "ambiguous_reference")
        (source "semantic")
        (range (start 17 18) (end 17 23))
        (related-information
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 14 20) (end 14 31))
          )
          (related
            (uri "memory://snapshot/ambiguous_imported_name.md")
            (range (start 15 21) (end 15 32))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:ad0ff65bdb9981fc023cbc512ed8ce9d1b6884c1835eabc5cf74a18520731a71"))
  (declarations
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A::Motor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B::Motor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Left")) (specialization (reference "Right")))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both::w"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "wheel")))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::ByImports"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "A") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "B") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::ByImports::m"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left::wheel"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right::wheel"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "A") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "B") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 0))
      (authored-target "Left")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 1))
      (authored-target "Right")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both::w"))) (kind subsetting) (ordinal 0))
      (authored-target "wheel")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left::wheel")) (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right::wheel")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::ByImports::m"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A::Motor")) (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B::Motor")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B")))))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both::w"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left::wheel"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right::wheel"))) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both")))
      (supertype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both::w")))
      (featured-by (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both")))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left")))
      (subtype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left::wheel")))
      (featured-by (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left")))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right")))
      (subtype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right::wheel")))
      (featured-by (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right")))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")))
      (subtype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m")))
      (type (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")) (source direct))
      (supertype (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 16 21) (end 16 25)) (probe (position 16 21))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 0) (authored-target "Left")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 16 27) (end 16 32)) (probe (position 16 27))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both"))) (kind specialization) (ordinal 1) (authored-target "Right")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 17 18) (end 17 23)) (probe (position 17 18))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Both::w"))) (kind subsetting) (ordinal 0) (authored-target "wheel")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Left::wheel")) (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Right::wheel")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 4 23) (end 4 27)) (probe (position 4 23))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 5 23) (end 5 27)) (probe (position 5 23))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "ByImports")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 6 17) (end 6 22)) (probe (position 6 17))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::ByImports::m"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status ambiguous) (candidates (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A::Motor")) (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B::Motor")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 9 23) (end 9 27)) (probe (position 9 23))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::A")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 10 23) (end 10 27)) (probe (position 10 23))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (path (named (kind package) (name "Ambiguity")) (named (kind package) (name "Shadowed")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::B")))))
    )
  )
  (query (document "memory://snapshot/ambiguous_imported_name.md") (range (start 12 17) (end 12 22)) (probe (position 12 17))
    (reference (id (source (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::m"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/ambiguous_imported_name.md") (qualified-name "Ambiguity::Shadowed::Motor")))))
    )
  )
)
~~~
