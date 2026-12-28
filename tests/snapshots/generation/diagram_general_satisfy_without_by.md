# META
~~~ini
description=A satisfy without `by` is the arrow from the element it is written in, as `satisfy light by casing` would be. One that is inherited has no arrow of its own: its verdict is about the element that declares it.
specification=SysML 2.0 7.21.4 Satisfy Requirement Usages (without an explicit satisfying feature, it is given by the containing definition or usage) and Table 20 (the shorthand notation: both forms have the same arrow)
specification_url=https://www.omg.org/spec/SysML/2.0/PDF
type=generate
libraries=standard
plugin=native:diagram
viewKind=general-view
viewDocument=diagram_general_satisfy_without_by.md
viewQualifiedName=Pumps::structure
~~~
# SOURCE
~~~sysml
package Pumps {
    private import ScalarValues::Integer;
    private import StandardViewDefinitions::*;
    part def Component { attribute mass : Integer; }
    requirement def MaxMass {
        subject component : Component;
        attribute limit : Integer;
        require constraint { component.mass <= limit }
    }
    package Limits {
        requirement light : MaxMass { :>> limit = 8; }
        requirement strong : MaxMass { :>> limit = 100; }
        requirement short : MaxMass { :>> limit = 1; }
    }
    package Design {
        part def Flange :> Component {
            :>> mass = 9;
            satisfy Limits::light;
            not satisfy Limits::strong;
        }
        part casing : Component {
            :>> mass = 5;
            satisfy Limits::light;
            part rotor : Component { :>> mass = 3; satisfy Limits::light; }
            satisfy Limits::short by rotor;
        }
        part flange : Flange;
        part gasket : Component {
            requirement thin : MaxMass { :>> limit = 2; }
            satisfy thin;
            satisfy requirement soft : MaxMass { :>> limit = 3; }
        }
        part spareGasket :> gasket;
    }
    view structure : GeneralView {
        expose Limits::*;
        expose Design::*;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_general_satisfy_without_by.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "requirement_not_satisfied")
        (source "semantic")
        (range (start 17 12) (end 17 34))
        (related-information
          (related
            (uri "memory://snapshot/diagram_general_satisfy_without_by.md")
            (range (start 7 8) (end 7 54))
          )
        )
      )
      (diagnostic
        (severity warning)
        (code "requirement_not_satisfied")
        (source "semantic")
        (range (start 18 12) (end 18 39))
      )
      (diagnostic
        (severity warning)
        (code "requirement_not_satisfied")
        (source "semantic")
        (range (start 24 12) (end 24 43))
        (related-information
          (related
            (uri "memory://snapshot/diagram_general_satisfy_without_by.md")
            (range (start 7 8) (end 7 54))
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:7270c4702695862fb50fe018354cf3cba8306d706a921093cde109608bdc54cc") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (membershipImport (reference "ScalarValues::Integer") (import (shape membership) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Integer")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "mass") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "mass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Limits::light")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Limits::strong")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "mass") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "mass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Limits::light")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Limits::short")) (satisfyTarget (reference "rotor")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "mass") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "mass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Limits::light")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Flange")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "thin")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "limit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "limit")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "limit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "limit")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "gasket")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "limit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "limit")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "limit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "limit")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MaxMass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (effective-identification (name "limit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "limit")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (kind require-constraint) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind feature) (visibility default) (role result-expression)) (facts (expression-result (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default) (role result-expression)) (relationships (expressionOperand (reference "limit")) (memberAccessOperand (reference "component::mass")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Integer")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Limits")))))
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Design")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 0))))) (kind membershipImport) (ordinal 0))
      (authored-target "ScalarValues::Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (kind featureTyping) (ordinal 0))
      (authored-target "Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (kind specialization) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0))
      (authored-target "Limits::strong")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0))
      (authored-target "Limits::short")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0))
      (authored-target "rotor")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (kind featureTyping) (ordinal 0))
      (authored-target "Flange")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "thin")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (kind subsetting) (ordinal 0))
      (authored-target "gasket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (kind featureTyping) (ordinal 0))
      (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "component::mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (kind featureTyping) (ordinal 0))
      (authored-target "Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Limits")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits")))))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "Design")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (kind specialization) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfyTarget) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::notSatisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (target (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::subj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 9)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 5)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 3)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 3)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 2)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 8)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 1)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 100)))
    (evaluated (declaration (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (state non-constant))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::notSatisfiedRequirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::negatedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::falseEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::notSatisfiedRequirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralIntegerEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralIntegerEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::constraints")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))
      (type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::subj"))))
      (supertype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::subj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Rational")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 9))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 5))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 3))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 3))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 2))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 8))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 1))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (literal (value (kind integer) (integer 100))))
  (declaration (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (operator "<=" (feature-reference "component::mass" (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))) (feature-reference "limit" (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::falseEvaluations::falseValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::falseEvaluations::falseValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::falseEvaluations::falseValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (effective-element (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (authored-element (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))) (evaluation literal) (value (kind integer) (integer 9)) (literal (value (kind integer) (integer 9))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations::trueValue"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/requirements.md") (path (named (kind library-package) (name "Requirements")) (named (kind requirement-def) (name "RequirementCheck")) (anonymous (kind requirement) (ordinal 0)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass"))) (element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (effective-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (authored-element (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::result"))) (outcome resolved) (result-typing (status unsupported)) (evaluation non-constant) (operator "implies" (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "assumptions" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::assumptions"))))) (arguments)))) (invocation (callee (feature-reference "allTrue" (target (node (document "memory://snapshot/sysml.library/control_functions.md") (qualified-name "ControlFunctions::allTrue"))))) (arguments (invocation (callee (feature-reference "constraints" (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints"))))) (arguments))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "that::incomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::Clock")))) (evaluation non-constant) (feature-reference "that::localClock" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::Clock")))) (evaluation non-constant) (feature-reference "that::localClock" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (path (named (kind library-package) (name "Occurrences")) (named (kind class-def) (name "Occurrence")) (named (kind kerml-feature) (name "suboccurrences")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "that::incomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")))) (evaluation non-constant) (feature-reference "that::this" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1)))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")))) (evaluation non-constant) (feature-reference "that::this" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "that::thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (named (kind kerml-step) (name "subperformances")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "that::thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
)
~~~
# SATISFACTIONS
~~~sexpr
(satisfactions
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (verdict not-met) (claim does-not-hold)
    (constraint (kind requirement) (outcome false) (expression "component.mass <= limit") (operand "component.mass" "9") (operand "limit" "8")))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (verdict met) (claim does-not-hold)
    (constraint (kind requirement) (outcome true) (expression "component.mass <= limit") (operand "component.mass" "9") (operand "limit" "100")))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (verdict met) (claim holds)
    (constraint (kind requirement) (outcome true) (expression "component.mass <= limit") (operand "component.mass" "5") (operand "limit" "8")))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (verdict not-met) (claim does-not-hold)
    (constraint (kind requirement) (outcome false) (expression "component.mass <= limit") (operand "component.mass" "3") (operand "limit" "1")))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (verdict met) (claim holds)
    (constraint (kind requirement) (outcome true) (expression "component.mass <= limit") (operand "component.mass" "3") (operand "limit" "8")))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (verdict undetermined) (claim undecided)
    (constraint (kind requirement) (outcome undetermined) (expression "component.mass <= limit") (operand "component.mass") (operand "limit" "2"))
    (obstacle "'component.mass' has no value"))
  (satisfy (id (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (verdict undetermined) (claim undecided)
    (constraint (kind requirement) (outcome undetermined) (expression "component.mass <= limit") (operand "component.mass") (operand "limit" "3"))
    (obstacle "'component.mass' has no value"))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 2 19) (end 2 45)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 1 19) (end 1 40)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (anonymous (kind import) (ordinal 0))))) (kind membershipImport) (ordinal 0) (authored-target "ScalarValues::Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 3 42) (end 3 49)) (probe (position 3 42))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass"))) (kind featureTyping) (ordinal 0) (authored-target "Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 15 27) (end 15 36)) (probe (position 15 27))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange"))) (kind specialization) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 16 16) (end 16 20)) (probe (position 16 16))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 17 20) (end 17 33)) (probe (position 17 20))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 18 24) (end 18 38)) (probe (position 18 24))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part-def) (name "Flange")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0) (authored-target "Limits::strong")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 20 22) (end 20 31)) (probe (position 20 22))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 21 16) (end 21 20)) (probe (position 21 16))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 22 20) (end 22 33)) (probe (position 22 20))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 24 20) (end 24 33)) (probe (position 24 20))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0) (authored-target "Limits::short")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 24 37) (end 24 42)) (probe (position 24 37))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0) (authored-target "rotor")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 23 25) (end 23 34)) (probe (position 23 25))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::casing::rotor"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 23 41) (end 23 45)) (probe (position 23 41))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 23 59) (end 23 72)) (probe (position 23 59))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "casing")) (named (kind part) (name "rotor")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "Limits::light")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 26 22) (end 26 28)) (probe (position 26 22))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::flange"))) (kind featureTyping) (ordinal 0) (authored-target "Flange")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::Flange")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 27 22) (end 27 31)) (probe (position 27 22))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 29 20) (end 29 24)) (probe (position 29 20))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "thin")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 30 39) (end 30 46)) (probe (position 30 39))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::soft"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 30 53) (end 30 58)) (probe (position 30 53))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind satisfy) (name "soft")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 28 31) (end 28 38)) (probe (position 28 31))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket::thin"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 28 45) (end 28 50)) (probe (position 28 45))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Design")) (named (kind part) (name "gasket")) (named (kind requirement) (name "thin")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 32 28) (end 32 34)) (probe (position 32 28))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::spareGasket"))) (kind subsetting) (ordinal 0) (authored-target "gasket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design::gasket")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 10 28) (end 10 35)) (probe (position 10 28))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::light"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 10 42) (end 10 47)) (probe (position 10 42))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "light")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 12 28) (end 12 35)) (probe (position 12 28))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::short"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 12 42) (end 12 47)) (probe (position 12 42))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "short")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 11 29) (end 11 36)) (probe (position 11 29))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits::strong"))) (kind featureTyping) (ordinal 0) (authored-target "MaxMass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 11 43) (end 11 48)) (probe (position 11 43))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind package) (name "Limits")) (named (kind requirement) (name "strong")) (anonymous (kind default-reference) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 7 47) (end 7 52)) (probe (position 7 47))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "limit")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 7 29) (end 7 43)) (probe (position 7 29))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind requirement-def) (name "MaxMass")) (anonymous (kind require-constraint) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind memberAccessOperand) (ordinal 0) (authored-target "component::mass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component::mass")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 5 28) (end 5 37)) (probe (position 5 28))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::component"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Component")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 6 26) (end 6 33)) (probe (position 6 26))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::MaxMass::limit"))) (kind featureTyping) (ordinal 0) (authored-target "Integer")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Integer")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 34 21) (end 34 32)) (probe (position 34 21))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::structure"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 35 15) (end 35 24)) (probe (position 35 15))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Limits")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Limits")))))
    )
  )
  (query (document "memory://snapshot/diagram_general_satisfy_without_by.md") (range (start 36 15) (end 36 24)) (probe (position 36 15))
    (reference (id (source (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (path (named (kind package) (name "Pumps")) (named (kind view) (name "structure")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "Design")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_general_satisfy_without_by.md") (qualified-name "Pumps::Design")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:816b466e321c20af44b1ce3442304c413ae0e1a8b7ce1ffde9be67609dc8384a",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_general_satisfy_without_by.md",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/scalar_values.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        3,
        35,
        3,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        3,
        42,
        3,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        16,
        5,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        28,
        5,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        8,
        7,
        54
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        20,
        10,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        28,
        10,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        38,
        10,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        42,
        10,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        20,
        11,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        29,
        11,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        39,
        11,
        55
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        43,
        11,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        20,
        12,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        28,
        12,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        38,
        12,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        42,
        12,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        17,
        15,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        27,
        15,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        12,
        16,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        16,
        16,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        12,
        17,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        20,
        17,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        12,
        18,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        24,
        18,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        13,
        20,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        22,
        20,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        12,
        21,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        16,
        21,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        12,
        22,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        20,
        22,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        17,
        23,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        25,
        23,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        37,
        23,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        41,
        23,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        51,
        23,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        59,
        23,
        72
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        12,
        24,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        20,
        24,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        37,
        24,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        13,
        26,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        22,
        26,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        13,
        27,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        22,
        27,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        24,
        28,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        31,
        28,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        41,
        28,
        55
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        45,
        28,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        12,
        29,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        20,
        29,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        32,
        30,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        39,
        30,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        49,
        30,
        63
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        53,
        30,
        58
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        13,
        32,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        28,
        32,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        9,
        34,
        18
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Component"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Component::mass"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::Flange"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::Flange::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::casing"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::casing::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::casing::rotor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::casing::rotor::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::flange"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket::soft"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket::soft::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket::thin"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::gasket::thin::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Design::spareGasket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::light"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::light::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::short"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::short::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::strong"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::Limits::strong::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::MaxMass"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::MaxMass::component"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::MaxMass::limit"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Pumps::structure"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "ScalarValues::Integer"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Design::Flange",
      "source": 19,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::Flange",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::Flange",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Design::casing",
      "source": 27,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::casing",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::casing",
      "source": 37,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Design::casing::rotor",
      "source": 33,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::casing::rotor",
      "source": 35,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Pumps::Design::gasket",
      "source": 48,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Design::gasket::soft",
      "source": 52,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Design::gasket::thin",
      "source": 46,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Limits::light",
      "source": 7,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Limits::short",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Pumps::Limits::strong",
      "source": 11,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ConstraintUsage",
      "ownerQualifiedName": "Pumps::MaxMass",
      "source": 4,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "typing",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 91,
      "relationshipKind": "typing",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "noncomposite-membership",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "not-satisfy",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "satisfy",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "specializes",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "redefinition",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 87,
      "relationshipKind": "redefinition",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "satisfySource",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "satisfySource",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 77,
      "relationshipKind": "satisfySource",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 82,
      "relationshipKind": "satisfySource",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "noncomposite-membership",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "satisfy",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "redefinition",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "satisfySource",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "satisfySource",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "satisfyTarget",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "noncomposite-membership",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "satisfy",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "satisfy",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "redefinition",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "satisfySource",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "noncomposite-membership",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "noncomposite-membership",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "satisfy",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "satisfy",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "typing",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "satisfySource",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 94,
      "relationshipKind": "satisfySource",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "noncomposite-membership",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "noncomposite-membership",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "noncomposite-membership",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "noncomposite-membership",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "typing",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 99,
      "relationshipKind": "typing",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 61,
      "relationshipKind": "redefinition",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 110,
      "relationshipKind": "redefinition",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "noncomposite-membership",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "noncomposite-membership",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "noncomposite-membership",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "noncomposite-membership",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 63,
      "relationshipKind": "typing",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 112,
      "relationshipKind": "typing",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 73,
      "relationshipKind": "redefinition",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 122,
      "relationshipKind": "redefinition",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "subsetting",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 89,
      "relationshipKind": "subsetting",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "containment",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "noncomposite-membership",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "noncomposite-membership",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 124,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 132,
      "relationshipKind": "redefinition",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "containment",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "noncomposite-membership",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "noncomposite-membership",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 134,
      "relationshipKind": "typing",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 142,
      "relationshipKind": "redefinition",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 48,
      "relationshipKind": "containment",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 47,
      "relationshipKind": "noncomposite-membership",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 49,
      "relationshipKind": "noncomposite-membership",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 144,
      "relationshipKind": "typing",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 152,
      "relationshipKind": "redefinition",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 55,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 104,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 116,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 126,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 136,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 146,
      "relationshipKind": "typing",
      "source": 23
    }
  ],
  "selectedView": {
    "reference": 25,
    "kind": "general-view",
    "name": "structure",
    "source": 56
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 16,
        "provenance": "authored",
        "reference": 56,
        "source": 11,
        "target": 16
      },
      {
        "kind": "satisfy",
        "navigation": 29,
        "origin": 16,
        "provenance": "authored",
        "reference": 60,
        "source": 11,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 17,
        "provenance": "authored",
        "reference": 57,
        "source": 11,
        "target": 17
      },
      {
        "kind": "satisfy",
        "navigation": 37,
        "origin": 17,
        "provenance": "authored",
        "reference": 68,
        "source": 13,
        "target": 41
      },
      {
        "kind": "containment",
        "navigation": 31,
        "origin": 13,
        "provenance": "authored",
        "reference": 58,
        "source": 11,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 35,
        "origin": 15,
        "provenance": "authored",
        "reference": 66,
        "source": 13,
        "target": 15
      },
      {
        "kind": "satisfy",
        "navigation": 35,
        "origin": 15,
        "provenance": "authored",
        "reference": 69,
        "source": 13,
        "target": 37
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 33,
        "origin": 14,
        "provenance": "authored",
        "reference": 67,
        "source": 13,
        "target": 14
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 27,
        "origin": 12,
        "provenance": "authored",
        "reference": 59,
        "source": 11,
        "target": 12
      },
      {
        "kind": "typing",
        "navigation": 41,
        "origin": 18,
        "provenance": "authored",
        "reference": 76,
        "source": 18,
        "target": 33
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 20,
        "provenance": "implied",
        "reference": 73,
        "source": 18,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 21,
        "provenance": "implied",
        "reference": 74,
        "source": 18,
        "target": 21
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 19,
        "origin": 19,
        "provenance": "implied",
        "reference": 75,
        "source": 18,
        "target": 19
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 32,
        "provenance": "implied",
        "reference": 81,
        "source": 22,
        "target": 32
      },
      {
        "kind": "containment",
        "navigation": 48,
        "origin": 27,
        "provenance": "authored",
        "reference": 78,
        "source": 22,
        "target": 27
      },
      {
        "kind": "satisfy",
        "navigation": 48,
        "origin": 27,
        "provenance": "authored",
        "reference": 82,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 50,
        "origin": 28,
        "provenance": "authored",
        "reference": 79,
        "source": 22,
        "target": 28
      },
      {
        "kind": "satisfy",
        "navigation": 50,
        "origin": 28,
        "provenance": "authored",
        "reference": 83,
        "source": 22,
        "target": 28
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 30,
        "provenance": "implied",
        "reference": 89,
        "source": 28,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 29,
        "provenance": "implied",
        "reference": 87,
        "source": 28,
        "target": 29
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 52,
        "origin": 31,
        "provenance": "authored",
        "reference": 90,
        "source": 28,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 44,
        "origin": 23,
        "provenance": "authored",
        "reference": 80,
        "source": 22,
        "target": 23
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 25,
        "provenance": "implied",
        "reference": 99,
        "source": 23,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 24,
        "provenance": "implied",
        "reference": 97,
        "source": 23,
        "target": 24
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 46,
        "origin": 26,
        "provenance": "authored",
        "reference": 100,
        "source": 23,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 35,
        "provenance": "authored",
        "reference": 44,
        "source": 33,
        "target": 35
      },
      {
        "kind": "satisfy",
        "navigation": 21,
        "origin": 35,
        "provenance": "authored",
        "reference": 48,
        "source": 33,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 36,
        "provenance": "authored",
        "reference": 45,
        "source": 33,
        "target": 36
      },
      {
        "kind": "not-satisfy",
        "navigation": 23,
        "origin": 36,
        "provenance": "authored",
        "reference": 47,
        "source": 33,
        "target": 45
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 19,
        "origin": 34,
        "provenance": "authored",
        "reference": 46,
        "source": 33,
        "target": 34
      },
      {
        "kind": "subsetting",
        "navigation": 55,
        "origin": 0,
        "provenance": "authored",
        "reference": 111,
        "source": 0,
        "target": 22
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 10,
        "provenance": "implied",
        "reference": 110,
        "source": 0,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 48,
        "origin": 5,
        "provenance": "implied",
        "reference": 107,
        "source": 0,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 50,
        "origin": 6,
        "provenance": "implied",
        "reference": 108,
        "source": 0,
        "target": 6
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 8,
        "provenance": "implied",
        "reference": 91,
        "source": 6,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 7,
        "provenance": "implied",
        "reference": 88,
        "source": 6,
        "target": 7
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 52,
        "origin": 9,
        "provenance": "authored",
        "reference": 92,
        "source": 6,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 44,
        "origin": 1,
        "provenance": "implied",
        "reference": 109,
        "source": 0,
        "target": 1
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 3,
        "provenance": "implied",
        "reference": 101,
        "source": 1,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 2,
        "provenance": "implied",
        "reference": 98,
        "source": 1,
        "target": 2
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 46,
        "origin": 4,
        "provenance": "authored",
        "reference": 102,
        "source": 1,
        "target": 4
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 39,
        "provenance": "implied",
        "reference": 114,
        "source": 37,
        "target": 39
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 38,
        "provenance": "implied",
        "reference": 113,
        "source": 37,
        "target": 38
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 7,
        "origin": 40,
        "provenance": "authored",
        "reference": 115,
        "source": 37,
        "target": 40
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 43,
        "provenance": "implied",
        "reference": 119,
        "source": 41,
        "target": 43
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 42,
        "provenance": "implied",
        "reference": 118,
        "source": 41,
        "target": 42
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 15,
        "origin": 44,
        "provenance": "authored",
        "reference": 120,
        "source": 41,
        "target": 44
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 47,
        "provenance": "implied",
        "reference": 124,
        "source": 45,
        "target": 47
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 46,
        "provenance": "implied",
        "reference": 123,
        "source": 45,
        "target": 46
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 11,
        "origin": 48,
        "provenance": "authored",
        "reference": 125,
        "source": 45,
        "target": 48
      }
    ],
    "exposedRoots": [
      0,
      11,
      18,
      22,
      33,
      37,
      41,
      45
    ],
    "kind": "general-view",
    "metadata": {
      "roots": [
        0,
        11,
        18,
        22,
        33,
        37,
        41,
        45
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              10
            ],
            "provenance": "inherited"
          },
          {
            "kind": "requirements",
            "members": [
              1,
              5,
              6
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "spareGasket",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:b87b0b8c1609e20190fa9bad80599140f5222cb859e4af126bf81bfa3bad79fb",
        "reference": 15,
        "source": 54,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              3
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              4
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              2
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "thin",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:9f2dd7ad074207966b6bfdc1bbc1c53db719f9eca6f736caaeac85d8f67ef1cf",
        "reference": 13,
        "source": 44,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 1,
        "presentationKey": "p:becfacf0052e24d2d280b457a04803861ed112bce07d3a6e5ccefe9e13def8e0",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 1,
        "presentationKey": "p:8bfdcdc1e5551f3ac74e4a43a6534ba0c1ce3f24ad801cff0f61f10389f4e367",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 1,
        "presentationKey": "p:8e722296b1b4eab6138d51906e38e69224eae55a574fa79df4e143b7f87704d1",
        "reference": 37,
        "source": 46,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 2"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:6de636eab1af9a50e3c4a7174c8e8fcc8eb6bf97bbd6a16345e282e042ec76a5",
        "reference": 35,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "'component.mass' has no value"
          ],
          "verdict": "undetermined"
        },
        "source": 48,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              8
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              9
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              7
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": "soft",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:f0ebe3e2244662557e1c632d29e0dc2659f0a2db0ec5d3d93dbc029f8ec64607",
        "reference": 11,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "'component.mass' has no value"
          ],
          "verdict": "undetermined"
        },
        "source": 50,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 6,
        "presentationKey": "p:f41e4d209279b7d700c7d12a6f18e1ef619acddfc77284c4569961917bad8d8d",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 6,
        "presentationKey": "p:7c4777fa0cb79778514c128905c1ad7704468e75083df7cbd1222f0e7f507b53",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 6,
        "presentationKey": "p:4d5c8ff2da30f5b1a27c28711aff420fef23cfc8dd792890d7af1b4051941411",
        "reference": 36,
        "source": 52,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 3"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "mass",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:f2b1248cbed550eaf89c00a97b7fa7c91180962058b753008d3f0a6229dea43a",
        "reference": 1,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Integer",
              "reference": 26
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              12
            ],
            "provenance": "direct"
          },
          {
            "kind": "parts",
            "members": [
              13
            ],
            "provenance": "direct"
          },
          {
            "kind": "requirements",
            "members": [
              16,
              17
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "casing",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:00ed461a9cabd775f2751c57e854f9b4b90409c64040b55e011519f0388d6faa",
        "reference": 4,
        "source": 25,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "mass",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 11,
        "presentationKey": "p:b3ca11362bf99441d874ad8f28448a9f6a56a41082e04beeb4dbeb54006652dd",
        "reference": 30,
        "source": 27,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 5"
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              14
            ],
            "provenance": "direct"
          },
          {
            "kind": "requirements",
            "members": [
              15
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "rotor",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:a1604e457044568e1788694bbe13713f2acc37a54a98ccf17706b06fccfa28d6",
        "reference": 6,
        "source": 31,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "mass",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 13,
        "presentationKey": "p:e9355591d07af5d7c1a497660841170befbb92680be53234601cdccdb4bbf461",
        "reference": 33,
        "source": 33,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 3"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:28b6b9d2909393720e5cff33427d524ec85fe5a369b8c2d4428c2d2fc3f45c6e",
        "reference": 34,
        "satisfaction": {
          "claimHolds": true,
          "reasons": [
            "`component.mass <= limit` is true (component.mass = 3, limit = 8)"
          ],
          "verdict": "met"
        },
        "source": 35,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:fe54fa911f277d082b1401da06c3b22cf50235d6baf891e8ac1b7878333bc96e",
        "reference": 31,
        "satisfaction": {
          "claimHolds": true,
          "reasons": [
            "`component.mass <= limit` is true (component.mass = 5, limit = 8)"
          ],
          "verdict": "met"
        },
        "source": 29,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:69935e697a7778a8010ed44eae14b00dea4ec4137f88579f0920592695f42805",
        "reference": 32,
        "satisfaction": {
          "claimHolds": false,
          "reasons": [
            "`component.mass <= limit` is false (component.mass = 3, limit = 1)"
          ],
          "verdict": "not-met"
        },
        "source": 37,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              19
            ],
            "provenance": "inherited"
          },
          {
            "kind": "requirements",
            "members": [
              20,
              21
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "flange",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:afc93580955a42f61be6e3853d556ba230d5f66dc1459cecb5233961c30537d8",
        "reference": 8,
        "source": 40,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Flange",
              "reference": 2
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "mass",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 18,
        "presentationKey": "p:166c5fdd949e62d3d13409b0980c3f29f003f6e80f7e025b5b0a1b3b5c6e1f6a",
        "reference": 27,
        "source": 19,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 9"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 18,
        "presentationKey": "p:9ae040911d0b13d2aef060c73f0a0575f3961b20792c568708f24fed5448e8d0",
        "reference": 28,
        "satisfaction": {
          "claimHolds": false,
          "reasons": [
            "`component.mass <= limit` is false (component.mass = 9, limit = 8)"
          ],
          "verdict": "not-met"
        },
        "source": 21,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "not"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 18,
        "presentationKey": "p:f4a64011ede6aa0e9a6b8b38241ccc8ded16a74ed67f0285dba07c790fef91dc",
        "reference": 29,
        "satisfaction": {
          "claimHolds": false,
          "reasons": [
            "`component.mass <= limit` is true (component.mass = 9, limit = 100)"
          ],
          "verdict": "met"
        },
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              32
            ],
            "provenance": "inherited"
          },
          {
            "kind": "requirements",
            "members": [
              23,
              27,
              28
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "gasket",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:346c811570c17e09ddf7095103fe1c165bdb570cba357463b305935109727b9e",
        "reference": 9,
        "source": 42,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              25
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              26
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              24
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "thin",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:01d0cc0aa8817ea7269dc30eb203301c3d99a17791f1bcc632184da2d469a17c",
        "reference": 13,
        "source": 44,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:d8d7c94afb3d2f001fd99970309a6f257a3cf43d24354635df8bd746bd4fe1e4",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 23,
        "presentationKey": "p:b9b1db997ee8a33783ae6848f5cc19878289e89a813028b12c346d2fc40baefd",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 23,
        "presentationKey": "p:0ff0b35b7e27ec983fc765543e14c421b4b1d748912568f758d964f323463096",
        "reference": 37,
        "source": 46,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 2"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:c2abf7ff508df09170f51ae6f577278fcab583364ec406d9d4e0b51065239ee7",
        "reference": 35,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "'component.mass' has no value"
          ],
          "verdict": "undetermined"
        },
        "source": 48,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              30
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              31
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              29
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": "soft",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:0f111db648fa64e6a6ce63ae41ea8b5ea7dac91050c95366c240d4dc9cd9e417",
        "reference": 11,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "'component.mass' has no value"
          ],
          "verdict": "undetermined"
        },
        "source": 50,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:812bf120b885d6cab66259b039fe7ef599242779289f6b867b5992da9adffee9",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 28,
        "presentationKey": "p:e58c980c916478b7cc1ad56b5b20030d8d2c137011e5fa26ef9e788a0c07b96e",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 28,
        "presentationKey": "p:d7273e2fb5f00a15f8feab520d5a292b1e74599f62ac2db7732c8819860af7c6",
        "reference": 36,
        "source": 52,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 3"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "mass",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:9bd84f0c007c0414988363cf4425756bf2f4b5e6456620d5ebf5884d523e89fb",
        "reference": 1,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Integer",
              "reference": 26
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              34
            ],
            "provenance": "direct"
          },
          {
            "kind": "requirements",
            "members": [
              35,
              36
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartDefinition",
        "multiplicity": null,
        "name": "Flange",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:fb98c8ffe03553ff31bbb68fe39ae790af01ba9813a96413e7ed0199e0c2440b",
        "reference": 2,
        "source": 17,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "mass",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 33,
        "presentationKey": "p:6041611a3b08f89ee77cb18ea48d26b3463a536bc9ad3323db7843c13255b76c",
        "reference": 27,
        "source": 19,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 9"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 33,
        "presentationKey": "p:4cd1bcb396335eff672d3ff257f2437b90ff19d278206c7c66d64a7a44b47c00",
        "reference": 28,
        "satisfaction": {
          "claimHolds": false,
          "reasons": [
            "`component.mass <= limit` is false (component.mass = 9, limit = 8)"
          ],
          "verdict": "not-met"
        },
        "source": 21,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "not"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 33,
        "presentationKey": "p:a3ccb8ab665d3c88444ba5de5365ac2799202534a64dc35775e21e50af53da4b",
        "reference": 29,
        "satisfaction": {
          "claimHolds": false,
          "reasons": [
            "`component.mass <= limit` is true (component.mass = 9, limit = 100)"
          ],
          "verdict": "met"
        },
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              39
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              40
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              38
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "light",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:cbb40e8e4b550383174664737c8d7c60b5fd90929f641000c0bd5f83a8b162c0",
        "reference": 16,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 37,
        "presentationKey": "p:08a481d214a4f4fc450df46dec575bbc5374eb64c12207c1d499107ee4451e7d",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 37,
        "presentationKey": "p:e0b37def10af44b2901f289d03ae31d350bd447c62ef20c660ae9c44ce59373c",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 37,
        "presentationKey": "p:3fe9ee67dcd0369c274807c445b01e59dc9037de542790121aa82fade5c2bc54",
        "reference": 38,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 8"
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              43
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              44
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              42
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "short",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:31e512a1d989e8fd268f7f89ce74304e2df05a176a2831792ac870b556368598",
        "reference": 18,
        "source": 13,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 41,
        "presentationKey": "p:b33897f9aeb0cfae23e29434de2d08243056493f1da7081296802e36fe38fb31",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 41,
        "presentationKey": "p:c0bdc539e8bf16e5529113a4fa82e071eec0672015eee83f89c3d820851162fe",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 41,
        "presentationKey": "p:c66a737046358a7f0671563b57ac73934a1f55c6e61593570994be0d25289691",
        "reference": 39,
        "source": 15,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 1"
      },
      {
        "compartments": [
          {
            "kind": "subject",
            "members": [
              47
            ],
            "provenance": "inherited"
          },
          {
            "kind": "attributes",
            "members": [
              48
            ],
            "provenance": "direct"
          },
          {
            "kind": "constraints",
            "members": [
              46
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "strong",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:6e4f84202c055082146a249f4192f98db4a3dbf026106dbda0fd901aa03bcd6f",
        "reference": 20,
        "source": 9,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "MaxMass",
              "reference": 22
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConstraintUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 45,
        "presentationKey": "p:8f76ad65dd7c6a2a6369d13d69bfa11b250e64352a02f996d88bd48f63ec53a7",
        "reference": 41,
        "requiredConstraintText": "component.mass <= limit",
        "requirementConstraintKind": "requirement",
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "component",
        "notationRole": "reference-usage",
        "owner": 45,
        "presentationKey": "p:278f565a46a965236df392ec56f6eca407147e417f53e4e1ad18707365b7a689",
        "reference": 23,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Component",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "limit",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 45,
        "presentationKey": "p:f350f75a3e060b02156410c9c757359867400f79092b8132647469fd01a94b3f",
        "reference": 40,
        "source": 11,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 100"
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 26,
        "provenance": "authored",
        "reference": 61,
        "source": 11,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 30,
        "provenance": "authored",
        "reference": 63,
        "source": 16,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 38,
        "provenance": "authored",
        "reference": 64,
        "source": 17,
        "target": {
          "node": 41,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfyTarget",
        "navigation": 39,
        "provenance": "authored",
        "reference": 65,
        "source": 17,
        "target": {
          "node": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 32,
        "provenance": "authored",
        "reference": 70,
        "source": 13,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 36,
        "provenance": "authored",
        "reference": 72,
        "source": 15,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 34,
        "provenance": "authored",
        "reference": 71,
        "source": 14,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 28,
        "provenance": "authored",
        "reference": 62,
        "source": 12,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 41,
        "provenance": "authored",
        "reference": 77,
        "source": 18,
        "target": {
          "node": 33,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 22,
        "provenance": "authored",
        "reference": 52,
        "source": 20,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 24,
        "provenance": "authored",
        "reference": 53,
        "source": 21,
        "target": {
          "node": 45,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 20,
        "provenance": "authored",
        "reference": 50,
        "source": 19,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 43,
        "provenance": "authored",
        "reference": 84,
        "source": 22,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 42,
        "source": 32,
        "target": {
          "reference": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 49,
        "provenance": "authored",
        "reference": 85,
        "source": 27,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 51,
        "provenance": "authored",
        "reference": 93,
        "source": 28,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 128,
        "source": 30,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 53,
        "provenance": "authored",
        "reference": 95,
        "source": 31,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 45,
        "provenance": "authored",
        "reference": 103,
        "source": 23,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 129,
        "source": 25,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 47,
        "provenance": "authored",
        "reference": 105,
        "source": 26,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "specializes",
        "navigation": 18,
        "provenance": "authored",
        "reference": 49,
        "source": 33,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 22,
        "provenance": "authored",
        "reference": 54,
        "source": 35,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 24,
        "provenance": "authored",
        "reference": 55,
        "source": 36,
        "target": {
          "node": 45,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 20,
        "provenance": "authored",
        "reference": 51,
        "source": 34,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "subsetting",
        "navigation": 55,
        "provenance": "authored",
        "reference": 112,
        "source": 0,
        "target": {
          "node": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 43,
        "source": 10,
        "target": {
          "reference": 26,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 49,
        "provenance": "authored",
        "reference": 86,
        "source": 5,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 51,
        "provenance": "authored",
        "reference": 94,
        "source": 6,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 130,
        "source": 8,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 53,
        "provenance": "authored",
        "reference": 96,
        "source": 9,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 45,
        "provenance": "authored",
        "reference": 104,
        "source": 1,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 131,
        "source": 3,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 47,
        "provenance": "authored",
        "reference": 106,
        "source": 4,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 6,
        "provenance": "authored",
        "reference": 116,
        "source": 37,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 132,
        "source": 39,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 8,
        "provenance": "authored",
        "reference": 117,
        "source": 40,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 14,
        "provenance": "authored",
        "reference": 121,
        "source": 41,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 133,
        "source": 43,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 16,
        "provenance": "authored",
        "reference": 122,
        "source": 44,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 10,
        "provenance": "authored",
        "reference": 126,
        "source": 45,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 134,
        "source": 47,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 12,
        "provenance": "authored",
        "reference": 127,
        "source": 48,
        "target": {
          "reference": 24,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "general"
    }
  }
}

~~~
