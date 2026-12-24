# META
~~~ini
description=Compartment members keep the order of the model text, and each usage carries its authored value part and whether its name is only effective (SysML 2.0 8.2.3.6 usage-cp, Table 5)
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=generate
libraries=standard
require_complete_publication=true
plugin=native:diagram
viewKind=general-view
viewDocument=model.sysml
viewQualifiedName=Airfield::strip
~~~
# SOURCE
## model.sysml
~~~sysml
package Airfield {
    private import StandardViewDefinitions::*;
    private import ScalarValues::*;
    part def Runway {
        attribute width : Real;
        attribute length : Real;
        attribute isLit : Boolean;
        attribute wear : Real;
        attribute designator : String;
    }
    part def GrassStrip :> Runway {
        attribute zone : String = "A  1";
        attribute :>> length = 600 // surveyed
            + 20;
        attribute :>> isLit default false;
        attribute :>> wear := 0.0;
        attribute area : Real default = length * width;
    }
    view strip : GeneralView { expose GrassStrip; }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/model.sysml"
    (diagnostics
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/model.sysml"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:4cc7e047a400442d9cc7f8690119150beac1bdb840b16de633f026144218ddaa") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "ScalarValues") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Runway")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (kind attribute) (membership (kind feature) (visibility default)) (effective-identification (name "length") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "length")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (kind attribute) (membership (kind feature) (visibility default)) (effective-identification (name "isLit") (short-name absent) (provenance first-redefinition)) (feature-value (kind bind) (value (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (default true) (operator false)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "isLit")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (kind attribute) (membership (kind feature) (visibility default)) (effective-identification (name "wear") (short-name absent) (provenance first-redefinition)) (feature-value (kind assign) (value (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "wear")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (kind kerml-literal-boolean) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (kind kerml-literal-rational) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (kind attribute) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (default true)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Real")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind kerml-expression) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind owning) (visibility default)) (relationships (expressionOperand (reference "length")) (expressionOperand (reference "width")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (kind attribute) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "String")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (kind kerml-literal-string) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "String")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Boolean")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Real")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Real")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Real")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "GrassStrip")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "ScalarValues")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (kind specialization) (ordinal 0))
      (authored-target "Runway")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (kind redefinition) (ordinal 0))
      (authored-target "isLit")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (kind redefinition) (ordinal 0))
      (authored-target "wear")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (kind featureTyping) (ordinal 0))
      (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0))
      (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)))))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 1))
      (authored-target "width")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (kind featureTyping) (ordinal 0))
      (authored-target "String")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (kind featureTyping) (ordinal 0))
      (authored-target "String")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (kind featureTyping) (ordinal 0))
      (authored-target "Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (kind featureTyping) (ordinal 0))
      (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (kind featureTyping) (ordinal 0))
      (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (kind featureTyping) (ordinal 0))
      (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "GrassStrip")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (kind specialization) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0)))
    (relationship (kind expressionOperand) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalRationalEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-predicate) (name "LiteralBooleanEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralRationalEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalIntegerEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalStringEvaluations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralStringEvaluation")) (anonymous (kind parameter) (ordinal 0))))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (state evaluated) (value (kind integer) (integer 620)))
    (evaluated (declaration (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (state literal) (value (kind boolean) (boolean false)))
    (evaluated (declaration (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (state literal) (value (kind real) (real 0)))
    (evaluated (declaration (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (state non-constant))
    (evaluated (declaration (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (state literal) (value (kind string) (value "A  1")))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source inherited) (from (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source inherited) (from (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralBooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralBooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalBooleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralRationalEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalRationalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralRationalEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalRationalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1)))))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-predicate) (name "BooleanEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-predicate) (name "LiteralBooleanEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-predicate) (name "BooleanEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-predicate) (name "LiteralBooleanEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralRationalEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralRationalEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralStringEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalStringEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::LiteralStringEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::literalStringEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralStringEvaluation")) (anonymous (kind parameter) (ordinal 0))))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-function) (name "LiteralStringEvaluation")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Complex")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Number")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::NumericalValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Positive")))) (operator "+" (literal (value (kind integer) (integer 600))) (literal (value (kind integer) (integer 20)))))
  (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (literal (value (kind boolean) (boolean false))))
  (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))) (literal (value (kind real) (real 0))))
  (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))) (operator "*" (feature-reference "length" (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)))))) (feature-reference "width" (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))))))
  (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")))) (literal (value (kind string) (value "A  1"))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1)) (anonymous (kind kerml-literal-boolean) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2)) (anonymous (kind kerml-literal-rational) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)) (anonymous (kind kerml-expression) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 1)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 0))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (path (named (kind library-package) (name "Performances")) (named (kind kerml-behavior) (name "Performance")) (anonymous (kind kerml-feature) (ordinal 1))))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")))) (evaluation non-constant) (feature-reference "thisPerformance" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0))))) (element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (effective-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (authored-element (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::thisPerformance"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "zone")) (anonymous (kind kerml-literal-string) (ordinal 0)))))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (effective-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (authored-element (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::isSolid"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation non-constant) (invocation (callee (feature-reference "isEmpty" (target (node (document "memory://snapshot/sysml.library/sequence_functions.md") (qualified-name "SequenceFunctions::isEmpty"))))) (arguments (feature-reference "voids" (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item::voids")))))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::dispatchScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::incomingTransferSort"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::IncomingTransferSort")))) (evaluation non-constant) (feature-reference "earlierFirstIncomingTransferSort" (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::earlierFirstIncomingTransferSort")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isDispatch"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean false)) (literal (value (kind boolean) (boolean false))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::isRunToCompletion"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))) (evaluation literal) (value (kind boolean) (boolean true)) (literal (value (kind boolean) (boolean true))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::localClock"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::UniversalClockLife")))) (evaluation non-constant) (feature-reference "universalClock" (target (node (document "memory://snapshot/sysml.library/clocks.md") (qualified-name "Clocks::universalClock")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::portionOfLife"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::runToCompletionScope"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
  (contextual (context (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (effective-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (authored-element (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::this"))) (outcome resolved) (result-typing (status resolved) (types (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip")))) (evaluation non-constant) (feature-reference "self" (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::self")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/model.sysml") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 2 19) (end 2 34)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "ScalarValues")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 10 27) (end 10 33)) (probe (position 10 27))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip"))) (kind specialization) (ordinal 0) (authored-target "Runway")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 12 22) (end 12 28)) (probe (position 12 22))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 14 22) (end 14 27)) (probe (position 14 22))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 1))))) (kind redefinition) (ordinal 0) (authored-target "isLit")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 15 22) (end 15 26)) (probe (position 15 22))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 2))))) (kind redefinition) (ordinal 0) (authored-target "wear")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 16 25) (end 16 29)) (probe (position 16 25))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::area"))) (kind featureTyping) (ordinal 0) (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 16 40) (end 16 46)) (probe (position 16 40))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 0) (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (anonymous (kind attribute) (ordinal 0)))))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 16 49) (end 16 54)) (probe (position 16 49))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind part-def) (name "GrassStrip")) (named (kind attribute) (name "area")) (anonymous (kind kerml-expression) (ordinal 0))))) (kind expressionOperand) (ordinal 1) (authored-target "width")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 11 25) (end 11 31)) (probe (position 11 25))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip::zone"))) (kind featureTyping) (ordinal 0) (authored-target "String")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 8 31) (end 8 37)) (probe (position 8 31))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::designator"))) (kind featureTyping) (ordinal 0) (authored-target "String")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::String")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 6 26) (end 6 33)) (probe (position 6 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::isLit"))) (kind featureTyping) (ordinal 0) (authored-target "Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 5 27) (end 5 31)) (probe (position 5 27))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::length"))) (kind featureTyping) (ordinal 0) (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 7 25) (end 7 29)) (probe (position 7 25))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::wear"))) (kind featureTyping) (ordinal 0) (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 4 26) (end 4 30)) (probe (position 4 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::Runway::width"))) (kind featureTyping) (ordinal 0) (authored-target "Real")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Real")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 18 17) (end 18 28)) (probe (position 18 17))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::strip"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 18 38) (end 18 48)) (probe (position 18 38))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Airfield")) (named (kind view) (name "strip")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "GrassStrip")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Airfield::GrassStrip")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 15,
  "modelDigest": "blake3:66c414bcdbc3c9900d16a30db53e489fe464008d606c4e911b4b5ddee3c69e0d",
  "documents": [
    {
      "uri": "memory://snapshot/model.sysml",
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
        4,
        18,
        4,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        26,
        4,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        18,
        8,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        31,
        8,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        13,
        10,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        27,
        10,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        18,
        11,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        25,
        11,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        8,
        13,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        22,
        12,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        8,
        14,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        22,
        14,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        8,
        15,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        22,
        15,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        18,
        16,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        25,
        16,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        9,
        18,
        14
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::GrassStrip"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::GrassStrip::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::GrassStrip::area"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::GrassStrip::zone"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway::designator"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway::isLit"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway::length"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway::wear"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::Runway::width"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Airfield::strip"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "ScalarValues::Real"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "ScalarValues::String"
    },
    {
      "kind": "source-anchor",
      "metaclass": "AttributeUsage",
      "ownerQualifiedName": "Airfield::GrassStrip",
      "source": 8,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "AttributeUsage",
      "ownerQualifiedName": "Airfield::GrassStrip",
      "source": 10,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "AttributeUsage",
      "ownerQualifiedName": "Airfield::GrassStrip",
      "source": 12,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "specializes",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "redefinition",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "redefinition",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "redefinition",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "typing",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "typing",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "typing",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "typing",
      "source": 9
    }
  ],
  "selectedView": {
    "reference": 10,
    "kind": "general-view",
    "name": "strip",
    "source": 16
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "noncomposite-membership",
        "navigation": 8,
        "origin": 1,
        "provenance": "authored",
        "reference": 16,
        "source": 0,
        "target": 1
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 10,
        "origin": 2,
        "provenance": "authored",
        "reference": 17,
        "source": 0,
        "target": 2
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 12,
        "origin": 3,
        "provenance": "authored",
        "reference": 18,
        "source": 0,
        "target": 3
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 7,
        "provenance": "implied",
        "reference": 19,
        "source": 0,
        "target": 7
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 14,
        "origin": 4,
        "provenance": "authored",
        "reference": 20,
        "source": 0,
        "target": 4
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 5,
        "provenance": "authored",
        "reference": 21,
        "source": 0,
        "target": 5
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 6,
        "provenance": "implied",
        "reference": 22,
        "source": 0,
        "target": 6
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "general-view",
    "metadata": {
      "roots": [
        0
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              5,
              1,
              2,
              3,
              4
            ],
            "provenance": "direct"
          },
          {
            "kind": "attributes",
            "members": [
              7,
              6
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartDefinition",
        "multiplicity": null,
        "name": "GrassStrip",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:b5a9496db608c970d778970ed04901039f32bdf603ad83d0ea72b819a6fcfad4",
        "reference": 0,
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
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "length",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:46c2dee2b99e1b5f7946c0057b0cf5bd9007295a4c647199c8803d698c10f762",
        "reference": 13,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "= 600 + 20"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "isLit",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d0f0809da3279cd89eae926606c51bb26565288e3d55f4773840290af6239487",
        "reference": 14,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": "default false"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "wear",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:809937088324fa17983a2371c0397fcbc37860c65327a1b753e75830c5b8cba2",
        "reference": 15,
        "source": 12,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        },
        "valuePart": ":= 0.0"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "area",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:36c4a0425bd0bf3b2ed10cf6b11c9822e16478b5a243ef114e52b622f014f809",
        "reference": 2,
        "source": 14,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Real",
              "reference": 11
            }
          ]
        },
        "valuePart": "default = length * width"
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "zone",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:5dd6366332df332c0c50cd8a10acf800c5becfdd66676efd5639f5a9b1b3f910",
        "reference": 3,
        "source": 6,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "String",
              "reference": 12
            }
          ]
        },
        "valuePart": "= \"A  1\""
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "designator",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:c4586dc84d3549a8f9f5bcfaa65fef2e2368f6bfe46db0153d4860b1f848c021",
        "reference": 5,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "String",
              "reference": 12
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "width",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:5ee7722f4e31261dc0cc57e91e0680e31880580efdd44254ab85c25459adb6fc",
        "reference": 9,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Real",
              "reference": 11
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "specializes",
        "navigation": 5,
        "provenance": "authored",
        "reference": 23,
        "source": 0,
        "target": {
          "reference": 4,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 9,
        "provenance": "authored",
        "reference": 24,
        "source": 1,
        "target": {
          "reference": 7,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 11,
        "provenance": "authored",
        "reference": 25,
        "source": 2,
        "target": {
          "reference": 6,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 13,
        "provenance": "authored",
        "reference": 26,
        "source": 3,
        "target": {
          "reference": 8,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 30,
        "source": 7,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 15,
        "provenance": "authored",
        "reference": 27,
        "source": 4,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 7,
        "provenance": "authored",
        "reference": 28,
        "source": 5,
        "target": {
          "reference": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 29,
        "source": 6,
        "target": {
          "reference": 12,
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
