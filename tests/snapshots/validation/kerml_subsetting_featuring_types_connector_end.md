# META
~~~ini
description=KerML 8.3.3.3.10 validateSubsettingFeaturingTypes applied to a connector end: the feature an end references must be accessible from the connector, so a nested feature is named with dot notation
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.3.3.10 validateSubsettingFeaturingTypes
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.3.3.10:validateSubsettingFeaturingTypes
coverage_role=secondary
type=file
~~~
# SOURCE
~~~sysml
package Access {
    port def Shaft;
    part def Engine { port drive : Shaft; }
    part def Wheel { port hub : ~Shaft; }
    part car {
        part engine : Engine;
        part wheel : Wheel;
        // Conforming: dot notation reaches each nested port from the connector's context.
        connect engine.drive to wheel.hub;
        // Invalid: Engine::drive and Wheel::hub are featured by their definitions, which are not
        // accessible from car.
        connect Engine::drive to Wheel::hub;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 4 4) (end 12 5))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 4 4) (end 12 5))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:75e9549a19b504701a867136a1cae2f8a60f936a308d6d288e827a4d6b7e364d"))
  (declarations
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft"))) (kind port-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (kind conjugated-port-def) (membership (kind owning) (visibility default)) (effective-identification (name "~Shaft") (short-name absent) (provenance original-port-definition)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind bare-connect) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "engine::drive")) (memberAccessOperand (reference "wheel::hub")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind bare-connect) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (connectorEnd (reference "Engine::drive")) (connectorEnd (reference "Wheel::hub")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Engine")))))
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Wheel")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 0))
      (authored-target "Engine::drive")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 1))
      (authored-target "Wheel::hub")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "engine::drive")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "wheel::hub")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (kind featureTyping) (ordinal 0))
      (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")))))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (kind featureTyping) (ordinal 0))
      (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 0)))
    (relationship (kind connectorEnd) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine"))) (provenance implied))
    (relationship (kind conjugation) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")))
      (subtype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")))
      (type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")))
      (subtype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0)))))
      (subtype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")))
      (subtype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")))
      (type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (provenance authored))
      (type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (source direct))
      (effective-type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (supertype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind port-def) (name "Shaft")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car")))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car")))
      (type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel")))
      (featured-by (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car")))
      (type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")) (scopes any))
    )
)
~~~
# CONNECTIONS
~~~sexpr
(connections
  (connector (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (terminal (resolved (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))) (path (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine")) (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) "engine::drive")) (end bare (feature-chain (root (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (terminal (resolved (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))) (path (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel")) (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) "wheel::hub")))
  (connector (id (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connection) (end bare (feature (resolved (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))))) (end bare (feature (resolved (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 2 35) (end 2 40)) (probe (position 2 35))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 3 33) (end 3 38)) (probe (position 3 33))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Shaft")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 11 16) (end 11 29)) (probe (position 11 16))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 0) (authored-target "Engine::drive")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 11 33) (end 11 43)) (probe (position 11 33))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 1))))) (kind connectorEnd) (ordinal 1) (authored-target "Wheel::hub")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 8 16) (end 8 28)) (probe (position 8 16))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0) (authored-target "engine::drive")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine::drive")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 8 32) (end 8 41)) (probe (position 8 32))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (path (named (kind package) (name "Access")) (named (kind part) (name "car")) (anonymous (kind bare-connect) (ordinal 0))))) (kind memberAccessOperand) (ordinal 1) (authored-target "wheel::hub")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel::hub")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 5 22) (end 5 28)) (probe (position 5 22))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::engine"))) (kind featureTyping) (ordinal 0) (authored-target "Engine")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Engine")))))
    )
  )
  (query (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (range (start 6 21) (end 6 26)) (probe (position 6 21))
    (reference (id (source (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::car::wheel"))) (kind featureTyping) (ordinal 0) (authored-target "Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_subsetting_featuring_types_connector_end.md") (qualified-name "Access::Wheel")))))
    )
  )
)
~~~
