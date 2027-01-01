# META
~~~ini
description=KerML 8.3.4.5.3 checkConnectorTypeFeaturing, validated: each relatedFeature of a connector must be featured within the connector's featuring type, not only be accessible from it
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.4.5.3 checkConnectorTypeFeaturing (the Pilot reports it as validateConnectorTypeFeaturing)
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.5.3:checkConnectorTypeFeaturing
coverage_role=secondary
type=file
~~~
# SOURCE
~~~sysml
package Context {
    part def Engine;
    part def Panel;
    part def Car {
        part engine : Engine;
        part body {
            part panel : Panel;
        }
        // Conforming: owned by Car, the connector reaches the nested part with dot notation.
        connect engine to body.panel;
    }
    part def Truck {
        part engine : Engine;
        part body {
            part panel : Panel;
            // Invalid: engine is accessible from body, but it is featured by Truck, not by body,
            // the connector's context.
            connect engine to panel;
        }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_connector_type_featuring_related_features.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 5 8) (end 7 9))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 13 8) (end 18 9))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_connector_type_featuring_related_features.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 5 8) (end 7 9))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 13 8) (end 18 9))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:f1e4c07b71905b08e884d5bf09b333d1de3b1e1926471cfcc8dfb5ceb1bcf52a"))
  (declarations
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind bare-connect) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "engine")) (memberAccessOperand (reference "body::panel")))))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Panel")))))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Engine")))))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind bare-connect) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "engine")) (connectorEnd (reference "panel")))))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Panel")))))
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Engine")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0))
      (authored-target "engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "body::panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (kind featureTyping) (ordinal 0))
      (authored-target "Panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (kind featureTyping) (ordinal 0))
      (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0))
      (authored-target "engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 1))
      (authored-target "panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (kind featureTyping) (ordinal 0))
      (authored-target "Panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (kind featureTyping) (ordinal 0))
      (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")))))
  )
  (relationships
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body")))
      (type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car")))
      (type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")))
      (subtype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")))
      (subtype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body")))
      (type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine")))
      (featured-by (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck")))
      (type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")) (scopes any))
    )
)
~~~
# CONNECTIONS
~~~sexpr
(connections
  (connector (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))))) (end bare (feature-chain (root (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body"))) (terminal (resolved (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel")))) (path (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body")) (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) "body::panel")))
  (connector (id (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))))) (end bare (feature (resolved (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 9 16) (end 9 22)) (probe (position 9 16))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0) (authored-target "engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 9 26) (end 9 36)) (probe (position 9 26))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0) (authored-target "body::panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 6 25) (end 6 30)) (probe (position 6 25))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::body::panel"))) (kind featureTyping) (ordinal 0) (authored-target "Panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 4 22) (end 4 28)) (probe (position 4 22))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Car::engine"))) (kind featureTyping) (ordinal 0) (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 17 20) (end 17 26)) (probe (position 17 20))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 0) (authored-target "engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 17 30) (end 17 35)) (probe (position 17 30))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (path (named (kind package) (name "Context")) (named (kind part-def) (name "Truck")) (named (kind part) (name "body")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connectorEnd) (ordinal 1) (authored-target "panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 14 25) (end 14 30)) (probe (position 14 25))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::body::panel"))) (kind featureTyping) (ordinal 0) (authored-target "Panel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Panel")))))
    )
  )
  (query (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (range (start 12 22) (end 12 28)) (probe (position 12 22))
    (reference (id (source (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Truck::engine"))) (kind featureTyping) (ordinal 0) (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_connector_type_featuring_related_features.md") (qualified-name "Context::Engine")))))
    )
  )
)
~~~
