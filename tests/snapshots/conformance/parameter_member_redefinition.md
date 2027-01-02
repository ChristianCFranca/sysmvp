# META
~~~ini
description=Actor and subject members are parameters (SysML 8.3.21.2, 8.3.21.11), so binding an inherited one by name, as the OMG training model 'Use Case Usage Example' does, is not a silently overridden member; an ordinary attribute still is
type=file
~~~
# SOURCE
~~~sysml
package ParameterMembers {
    part def Person;
    part def Vehicle;
    attribute def Limit;
    use case def Ride {
        subject vehicle : Vehicle;
        actor driver : Person;
        actor passenger : Person;
        attribute limit : Limit;
    }
    part p : Person;
    use case ride : Ride {
        subject vehicle;
        actor driver = p;
        actor passenger = p;
        // Still reported: an attribute is not a parameter.
        attribute limit = 3;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/parameter_member_redefinition.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "duplicate_namespace_member")
        (source "semantic")
        (range (start 16 8) (end 16 28))
        (related-information
          (related
            (uri "memory://snapshot/parameter_member_redefinition.md")
            (range (start 8 8) (end 8 32))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "implicit_redefinition_without_operator")
        (source "semantic")
        (range (start 16 8) (end 16 28))
        (related-information
          (related
            (uri "memory://snapshot/parameter_member_redefinition.md")
            (range (start 8 8) (end 8 32))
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
  (document "memory://snapshot/parameter_member_redefinition.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "duplicate_namespace_member")
        (source "semantic")
        (range (start 16 8) (end 16 28))
        (related-information
          (related
            (uri "memory://snapshot/parameter_member_redefinition.md")
            (range (start 8 8) (end 8 32))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "implicit_redefinition_without_operator")
        (source "semantic")
        (range (start 16 8) (end 16 28))
        (related-information
          (related
            (uri "memory://snapshot/parameter_member_redefinition.md")
            (range (start 8 8) (end 8 32))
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:227f29259ce1b0fe426887b1a091b0b565daf35be42c39e4fa5a29a87b94b2f2"))
  (declarations
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (kind case-actor) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Limit")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (kind case-actor) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Ride")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::driver"))) (kind case-actor) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (expressionOperand (reference "p")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::limit"))) (kind attribute) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::passenger"))) (kind case-actor) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (expressionOperand (reference "p")))))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::vehicle"))) (kind subject) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (kind featureTyping) (ordinal 0))
      (authored-target "Limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (kind featureTyping) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (kind featureTyping) (ordinal 0))
      (authored-target "Ride")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "p")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "p")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::driver"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::driver"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::limit"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::limit"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::passenger"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::passenger"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::vehicle"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::vehicle"))) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (state non-constant))
    (evaluated (declaration (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 3)))
    (evaluated (declaration (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (state non-constant))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::driver")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::passenger")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::vehicle")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
      (type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")) (provenance authored))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")) (source direct))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::driver")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source inherited) (from (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source inherited) (from (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::limit")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (subtype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::limit")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::passenger")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source inherited) (from (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (source inherited) (from (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride::vehicle")))
      (featured-by (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride")))
      (effective-type (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")) (source inherited) (from (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle")) (scopes any feature))
      (supertype (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")) (scopes any))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))) (feature-reference "p" (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
  (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind attribute) (name "limit")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 3))))
  (declaration (id (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))) (feature-reference "p" (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 6 23) (end 6 29)) (probe (position 6 23))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::driver"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 8 26) (end 8 31)) (probe (position 8 26))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::limit"))) (kind featureTyping) (ordinal 0) (authored-target "Limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Limit")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 7 26) (end 7 32)) (probe (position 7 26))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::passenger"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 5 26) (end 5 33)) (probe (position 5 26))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride::vehicle"))) (kind featureTyping) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 10 13) (end 10 19)) (probe (position 10 13))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Person")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 11 20) (end 11 24)) (probe (position 11 20))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::ride"))) (kind featureTyping) (ordinal 0) (authored-target "Ride")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::Ride")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 13 23) (end 13 24)) (probe (position 13 23))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "driver")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "p")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
    )
  )
  (query (document "memory://snapshot/parameter_member_redefinition.md") (range (start 14 26) (end 14 27)) (probe (position 14 26))
    (reference (id (source (node (document "memory://snapshot/parameter_member_redefinition.md") (path (named (kind package) (name "ParameterMembers")) (named (kind use-case) (name "ride")) (named (kind case-actor) (name "passenger")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "p")
      (outcome (status resolved) (target (node (document "memory://snapshot/parameter_member_redefinition.md") (qualified-name "ParameterMembers::p")))))
    )
  )
)
~~~
