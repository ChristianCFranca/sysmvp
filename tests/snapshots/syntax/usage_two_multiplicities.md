# META
~~~ini
description=A usage declares at most one multiplicity, either before or after its typing (SysML 2.0 BNF FeatureSpecializationPart: MultiplicityPart appears once); a second multiplicity is refused
type=file
~~~
# SOURCE
~~~sysml
package Multiplicities {
    part def Wheel;
    part def Car {
        part wheels[4] : Wheel[4];
        part spares[1] : Wheel;
        part tires : Wheel[4];
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/usage_two_multiplicities.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_part_def_body_element")
        (source "parser")
        (range (start 3 8) (end 4 8))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/usage_two_multiplicities.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_part_def_body_element")
        (source "parser")
        (range (start 3 8) (end 4 8))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation true) (source-digest "blake3:fedcaf4e84e68da262191a30446ed4ca1d7ba46de54eb0f9f65a220aab372a15"))
  (declarations
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (kind part) (membership (kind feature) (visibility default)) (facts (multiplicity (lower 1) (upper 1))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Wheel")))))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (kind part) (membership (kind feature) (visibility default)) (facts (multiplicity (lower 4) (upper 4))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Wheel")))))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel"))) (kind part-def) (membership (kind owning) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (kind featureTyping) (ordinal 0))
      (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")))))
    (reference (id (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (kind featureTyping) (ordinal 0))
      (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 1)))
    (evaluated (declaration (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 4)))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares")))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
      (type (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (source direct))
      (supertype (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires")))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
      (type (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (source direct))
      (supertype (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car")))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")))
      (subtype (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares")) (scopes any))
      (subtype (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires")) (scopes any))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 1))))
  (declaration (id (node (document "memory://snapshot/usage_two_multiplicities.md") (path (named (kind package) (name "Multiplicities")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 4))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/usage_two_multiplicities.md") (range (start 4 25) (end 4 30)) (probe (position 4 25))
    (reference (id (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::spares"))) (kind featureTyping) (ordinal 0) (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")))))
    )
  )
  (query (document "memory://snapshot/usage_two_multiplicities.md") (range (start 5 21) (end 5 26)) (probe (position 5 21))
    (reference (id (source (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Car::tires"))) (kind featureTyping) (ordinal 0) (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/usage_two_multiplicities.md") (qualified-name "Multiplicities::Wheel")))))
    )
  )
)
~~~
