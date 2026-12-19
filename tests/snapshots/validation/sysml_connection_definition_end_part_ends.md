# META
~~~ini
description=KerML 8.3.4.4.2 validateAssociationRelatedTypes and validateAssociationBinarySpecialization and SysML 8.3.16.2 validateFlowDefinitionConnectionEnds count `end part` ends of SysML connection and flow definitions like plain `end` features
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=KerML 8.3.4.4.2 validateAssociationRelatedTypes
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.4.2:validateAssociationRelatedTypes
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Connections {
    part def Shaft;
    part def Motor;
    // Conforming: a connection definition with two `end part` ends.
    connection def Coupling {
        end part shaft : Shaft;
        end part motor : Motor;
    }
    // Violating validateAssociationRelatedTypes: a concrete connection definition with one end.
    connection def HalfCoupling {
        end part shaft : Shaft;
    }
    // Conforming: an abstract connection definition may leave its ends to specializations.
    abstract connection def OpenCoupling {
        end part shaft : Shaft;
    }
    // Violating validateFlowDefinitionConnectionEnds: a flow definition with three `end part` ends.
    flow def Split {
        end part source : Shaft;
        end part left : Motor;
        end part right : Motor;
    }
    // Violating validateAssociationBinarySpecialization: a specialization of a binary connection
    // definition stays binary.
    connection def TripleCoupling :> Coupling {
        end part :>> shaft;
        end part :>> motor;
        end part extra : Motor;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_connection_definition_end_part_ends.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "incomplete_connection_like_end_pair")
        (source "semantic")
        (range (start 9 4) (end 11 5))
      )
      (diagnostic
        (severity error)
        (code "invalid_binary_connection_like_end_count")
        (source "semantic")
        (range (start 20 8) (end 20 31))
      )
      (diagnostic
        (severity error)
        (code "invalid_binary_connection_like_end_count")
        (source "semantic")
        (range (start 27 8) (end 27 31))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_connection_definition_end_part_ends.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:6590e801df9a3e2cf39bfad55b7e10e34249c10cb8c30474d8ba34686fdb2061"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling"))) (kind connection-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling"))) (kind connection-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling"))) (kind connection-def) (membership (kind owning) (visibility default)) (facts (modifiers abstract)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split"))) (kind flow-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shaft")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (kind connection-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Coupling")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (effective-identification (name "shaft") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "shaft")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (effective-identification (name "motor") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "motor")))))
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers end)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Motor")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (kind specialization) (ordinal 0))
      (authored-target "Coupling")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (kind redefinition) (ordinal 0))
      (authored-target "motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor")))))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (kind featureTyping) (ordinal 0))
      (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (kind specialization) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling")))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling")))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (source inherited) (from (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling")))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (source inherited) (from (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra")))
      (featured-by (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling")))
      (type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")) (scopes any))
    )
)
~~~
# CONNECTIONS
~~~sexpr
(connections
  (connector (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling"))) (kind connection) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) unconnected) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) unconnected))
  (connector (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling"))) (kind connection) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) unconnected))
  (connector (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling"))) (kind connection) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) unconnected))
  (connector (id (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (kind connection) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) unconnected) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) unconnected) (end (name (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) unconnected))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 6 25) (end 6 30)) (probe (position 6 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 5 25) (end 5 30)) (probe (position 5 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 10 25) (end 10 30)) (probe (position 10 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::HalfCoupling::shaft"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 14 25) (end 14 30)) (probe (position 14 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::OpenCoupling::shaft"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 19 24) (end 19 29)) (probe (position 19 24))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::left"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 20 25) (end 20 30)) (probe (position 20 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::right"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 18 26) (end 18 31)) (probe (position 18 26))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Split::source"))) (kind featureTyping) (ordinal 0) (authored-target "Shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Shaft")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 24 37) (end 24 45)) (probe (position 24 37))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling"))) (kind specialization) (ordinal 0) (authored-target "Coupling")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 25 21) (end 25 26)) (probe (position 25 21))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "shaft")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::shaft")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 26 21) (end 26 26)) (probe (position 26 21))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (path (named (kind package) (name "Connections")) (named (kind connection-def) (name "TripleCoupling")) (anonymous (kind part) (ordinal 1))))) (kind redefinition) (ordinal 0) (authored-target "motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Coupling::motor")))))
    )
  )
  (query (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (range (start 27 25) (end 27 30)) (probe (position 27 25))
    (reference (id (source (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::TripleCoupling::extra"))) (kind featureTyping) (ordinal 0) (authored-target "Motor")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_connection_definition_end_part_ends.md") (qualified-name "Connections::Motor")))))
    )
  )
)
~~~
