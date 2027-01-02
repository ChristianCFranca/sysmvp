# META
~~~ini
description=KerML 8.3.3.3.8 validateRedefinitionDirectionConformance compares against featuringType.directionOf(redefinedFeature), which a conjugated port type reverses, whether the conjugated typing is authored or inherited
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.3.3.8 validateRedefinitionDirectionConformance
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.3.3.8:validateRedefinitionDirectionConformance
coverage_role=secondary
type=file
~~~
# SOURCE
~~~sysml
package ConjugatedDirections {
    item def Fuel;
    port def FuelPort { out item fuel : Fuel; }
    part def Vehicle { port fuelInPort : ~FuelPort; }
    // Conforming: the inherited ~FuelPort typing makes fuel an input here.
    part conforming : Vehicle {
        port :>> fuelInPort { in item :>> fuel; }
    }
    // Invalid: out keeps FuelPort's own direction, which the conjugation reversed.
    part invalid : Vehicle {
        port :>> fuelInPort { out item :>> fuel; }
    }
    part def Station {
        // Conforming: authored conjugated typing.
        port conjugated : ~FuelPort { in item :>> fuel; }
        // Invalid: FuelPort is not conjugated here, so fuel stays out.
        port plain : FuelPort { in item :>> fuel; }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "redefinition_direction_mismatch")
        (source "semantic")
        (range (start 10 43) (end 10 47))
        (related-information
          (related
            (uri "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md")
            (range (start 2 24) (end 2 45))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "redefinition_direction_mismatch")
        (source "semantic")
        (range (start 16 44) (end 16 48))
        (related-information
          (related
            (uri "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md")
            (range (start 2 24) (end 2 45))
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
  (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "redefinition_direction_mismatch")
        (source "semantic")
        (range (start 10 43) (end 10 47))
        (related-information
          (related
            (uri "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md")
            (range (start 2 24) (end 2 45))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "redefinition_direction_mismatch")
        (source "semantic")
        (range (start 16 44) (end 16 48))
        (related-information
          (related
            (uri "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md")
            (range (start 2 24) (end 2 45))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:4150443d85c2de47782ae40c56e330e8d3bd48d38edd1c7aadb541a7c54b9606"))
  (declarations
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (kind port-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (kind conjugated-port-def) (membership (kind owning) (visibility default)) (effective-identification (name "~FuelPort") (short-name absent) (provenance original-port-definition)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (kind item) (membership (kind feature) (visibility default)) (facts (direction out)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Fuel")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FuelPort") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (kind item) (membership (kind feature) (visibility default)) (facts (direction in)) (effective-identification (name "fuel") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuel")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FuelPort")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (kind item) (membership (kind feature) (visibility default)) (facts (direction in)) (effective-identification (name "fuel") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuel")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "FuelPort") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (kind port) (membership (kind feature) (visibility default)) (effective-identification (name "fuelInPort") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuelInPort")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind item) (membership (kind feature) (visibility default)) (facts (direction in)) (effective-identification (name "fuel") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuel")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Vehicle")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (kind port) (membership (kind feature) (visibility default)) (effective-identification (name "fuelInPort") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuelInPort")))))
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind item) (membership (kind feature) (visibility default)) (facts (direction out)) (effective-identification (name "fuel") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "fuel")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (kind featureTyping) (ordinal 0))
      (authored-target "Fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (kind featureTyping) (ordinal 0))
      (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (kind featureTyping) (ordinal 0))
      (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (kind featureTyping) (ordinal 0))
      (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (kind featureTyping) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuelInPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (kind featureTyping) (ordinal 0))
      (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuelInPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")))))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind conjugation) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated")))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (provenance authored))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (source direct))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated")))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain")))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain")))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (provenance authored))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (source direct))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming")))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid")))
      (type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid")))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind port-def) (name "FuelPort")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (source inherited) (from (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")) (scopes any))
      (supertype (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 2 40) (end 2 44)) (probe (position 2 40))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel"))) (kind featureTyping) (ordinal 0) (authored-target "Fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Fuel")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 14 27) (end 14 35)) (probe (position 14 27))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::conjugated"))) (kind featureTyping) (ordinal 0) (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 14 50) (end 14 54)) (probe (position 14 50))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "conjugated")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 16 21) (end 16 29)) (probe (position 16 21))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Station::plain"))) (kind featureTyping) (ordinal 0) (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 16 44) (end 16 48)) (probe (position 16 44))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part-def) (name "Station")) (named (kind port) (name "plain")) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 3 42) (end 3 50)) (probe (position 3 42))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort"))) (kind featureTyping) (ordinal 0) (authored-target "FuelPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 5 22) (end 5 29)) (probe (position 5 22))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::conforming"))) (kind featureTyping) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 6 17) (end 6 27)) (probe (position 6 17))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuelInPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 6 42) (end 6 46)) (probe (position 6 42))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "conforming")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 9 19) (end 9 26)) (probe (position 9 19))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::invalid"))) (kind featureTyping) (ordinal 0) (authored-target "Vehicle")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 10 17) (end 10 27)) (probe (position 10 17))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuelInPort")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::Vehicle::fuelInPort")))))
    )
  )
  (query (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (range (start 10 43) (end 10 47)) (probe (position 10 43))
    (reference (id (source (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (path (named (kind package) (name "ConjugatedDirections")) (named (kind part) (name "invalid")) (anonymous (kind port) (ordinal 0)) (anonymous (kind item) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "fuel")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_redefinition_direction_conformance_conjugated_port.md") (qualified-name "ConjugatedDirections::FuelPort::fuel")))))
    )
  )
)
~~~
