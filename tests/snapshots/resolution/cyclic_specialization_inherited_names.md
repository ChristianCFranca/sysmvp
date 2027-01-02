# META
~~~ini
description=References owned by a Type on a specialization cycle resolve against its inherited scope, which excludes the Type itself (KerML 8.3.3.1.10 Type::inheritedMemberships(excluded)); the redefinition settles, so it is neither non-converged nor a duplicate membership
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
type=file
~~~
# SOURCE
~~~sysml
package CyclicSpecialization {
    part def A :> C;
    part def B {
        part a : A;
    }
    part def C :> A, B {
        part a redefines B::a;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/cyclic_specialization_inherited_names.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:4b009208b20a46fab5dc57d0022ebbdd27f9d0b30e38a122b2fc3eb3b3421a44"))
  (declarations
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "C")))))
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "A")))))
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "A")) (specialization (reference "B")))))
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "B::a")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (kind specialization) (ordinal 0))
      (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")))))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (kind featureTyping) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")))))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")))))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 1))
      (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")))))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (kind redefinition) (ordinal 0))
      (authored-target "B::a")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (kind specialization) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 1)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (kind redefinition) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (cyclic true)
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a")) (scopes any))
      (subtype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")))
      (subtype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a")))
      (featured-by (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")))
      (type (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (provenance authored))
      (effective-type (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (source direct))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (scopes any))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")) (scopes any))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")) (scopes any))
      (subtype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (cyclic true)
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a")))
      (featured-by (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")))
      (effective-type (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (source inherited) (from (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")) (scopes any))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")) (scopes any))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a")) (scopes any feature))
      (supertype (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/cyclic_specialization_inherited_names.md") (range (start 1 18) (end 1 19)) (probe (position 1 18))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A"))) (kind specialization) (ordinal 0) (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C")))))
    )
  )
  (query (document "memory://snapshot/cyclic_specialization_inherited_names.md") (range (start 3 17) (end 3 18)) (probe (position 3 17))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a"))) (kind featureTyping) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")))))
    )
  )
  (query (document "memory://snapshot/cyclic_specialization_inherited_names.md") (range (start 5 18) (end 5 19)) (probe (position 5 18))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::A")))))
    )
  )
  (query (document "memory://snapshot/cyclic_specialization_inherited_names.md") (range (start 5 21) (end 5 22)) (probe (position 5 21))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C"))) (kind specialization) (ordinal 1) (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B")))))
    )
  )
  (query (document "memory://snapshot/cyclic_specialization_inherited_names.md") (range (start 6 25) (end 6 29)) (probe (position 6 25))
    (reference (id (source (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::C::a"))) (kind redefinition) (ordinal 0) (authored-target "B::a")
      (outcome (status resolved) (target (node (document "memory://snapshot/cyclic_specialization_inherited_names.md") (qualified-name "CyclicSpecialization::B::a")))))
    )
  )
)
~~~
