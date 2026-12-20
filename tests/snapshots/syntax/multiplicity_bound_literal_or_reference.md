# META
~~~ini
description=A multiplicity bound is a literal or a feature reference (SysML 2.0 BNF MultiplicityExpressionMember: LiteralExpression | FeatureReferenceExpression); an operator expression such as 1+1 is refused
type=file
~~~
# SOURCE
~~~sysml
package Bounds {
    part def Wheel;
    part def Car {
        attribute n = 2;
        part wheels : Wheel[1+1];
        part tires : Wheel[2];
        part spares : Wheel[0..n];
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/multiplicity_bound_literal_or_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_part_def_body_element")
        (source "parser")
        (range (start 4 8) (end 5 8))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/multiplicity_bound_literal_or_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "recovered_part_def_body_element")
        (source "parser")
        (range (start 4 8) (end 5 8))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation true) (source-digest "blake3:6368bbba0d7279a74759ece6d7a7ca2bdc8b7624bb1cfb969a89ad61f74c3c5f"))
  (declarations
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n"))) (kind attribute) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (kind part) (membership (kind feature) (visibility default)) (facts (multiplicity (lower 0) (upper expression))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Wheel")))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (expressionOperand (reference "n")))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (kind part) (membership (kind feature) (visibility default)) (facts (multiplicity (lower 2) (upper 2))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Wheel")))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel"))) (kind part-def) (membership (kind owning) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (kind featureTyping) (ordinal 0))
      (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")))))
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "n")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n")))))
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (kind featureTyping) (ordinal 0))
      (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 2)))
    (evaluated (declaration (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 0)))
    (evaluated (declaration (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (state evaluated) (value (kind integer) (integer 2)))
    (evaluated (declaration (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 2)))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n")))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
      (supertype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (subtype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares")))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
      (type (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (source direct))
      (supertype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires")))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
      (type (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (source direct))
      (supertype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car")))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")))
      (subtype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares")) (scopes any))
      (subtype (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires")) (scopes any))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind attribute) (name "n")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 2))))
  (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 0))))
  (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status unresolved)) (feature-reference "n" (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n")))))
  (declaration (id (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "tires")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 2))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (range (start 6 22) (end 6 27)) (probe (position 6 22))
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::spares"))) (kind featureTyping) (ordinal 0) (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")))))
    )
  )
  (query (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (range (start 6 31) (end 6 32)) (probe (position 6 31))
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (path (named (kind package) (name "Bounds")) (named (kind part-def) (name "Car")) (named (kind part) (name "spares")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "n")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::n")))))
    )
  )
  (query (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (range (start 5 21) (end 5 26)) (probe (position 5 21))
    (reference (id (source (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Car::tires"))) (kind featureTyping) (ordinal 0) (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/multiplicity_bound_literal_or_reference.md") (qualified-name "Bounds::Wheel")))))
    )
  )
)
~~~
