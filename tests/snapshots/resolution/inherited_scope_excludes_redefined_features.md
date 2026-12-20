# META
~~~ini
description=KerML 8.3.3.1.10 Type::inheritedMemberships removes every feature an owned feature redefines: the anonymous item that redefines Shape::length by length1 does not inherit length by name, so a recursive import of the item does not bring it in to compete with Quantities::length (OMG Annex A VehicleViews 635/647)
type=file
require_no_diagnostics=true
~~~
# SOURCE
~~~sysml
package RedefinedMembers {
    package Quantities { attribute length; }
    part def Shape { attribute length; }
    part def Holder { item shapes : Shape[*]; }
    package Config {
        part v : Holder {
            item :> shapes : Shape[1] {
                attribute length1 :>> length;
            }
        }
    }
    package Use {
        private import Quantities::*;
        private import Config::**;
        part def Measure {
            attribute d :> length;
        }
    }
}
~~~
# EXPECTED SEMANTICS
~~~sexpr
(fixture-semantics
  (relationship
    (kind subsetting)
    (source "RedefinedMembers::Use::Measure::d")
    (target "RedefinedMembers::Quantities::length")
    (provenance authored)
    (outcome resolved)))
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/inherited_scope_excludes_redefined_features.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:2da31b67e23418ecb482f62bb647e5273617b60732ea8921bbca4cd40caa1de4"))
  (declarations
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Holder")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind item) (membership (kind feature) (visibility default)) (facts (multiplicity (lower 1) (upper 1))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shape")) (subsetting (reference "shapes")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "length")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (kind item) (membership (kind feature) (visibility default)) (facts (multiplicity (lower unbounded) (upper unbounded))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Shape")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (kind kerml-literal-infinity) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length"))) (kind attribute) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length"))) (kind attribute) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Quantities") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (membershipImport (reference "Config") (import (shape membership) (recursive true))))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "length")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (kind featureTyping) (ordinal 0))
      (authored-target "Holder")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Shape")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "shapes")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (kind redefinition) (ordinal 0))
      (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (kind featureTyping) (ordinal 0))
      (authored-target "Shape")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Quantities")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0))
      (authored-target "Config")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (kind subsetting) (ordinal 0))
      (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure"))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 1)))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v")))
      (type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v")))
      (type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (source direct))
      (effective-type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (source inherited) (from (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes")) (scopes any feature))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1")))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)))))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes")))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))
      (type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")) (scopes any))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind part-def) (name "Holder")) (named (kind item) (name "shapes")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length")))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)))) (scopes any))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length")))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))
      (subtype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1")))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d")))
      (featured-by (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure")))
      (supertype (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length")) (scopes any feature))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 1))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 5 17) (end 5 23)) (probe (position 5 17))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config::v"))) (kind featureTyping) (ordinal 0) (authored-target "Holder")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 6 29) (end 6 34)) (probe (position 6 29))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Shape")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 6 20) (end 6 26)) (probe (position 6 20))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "shapes")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 7 38) (end 7 44)) (probe (position 7 38))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Config")) (named (kind part) (name "v")) (anonymous (kind item) (ordinal 0)) (named (kind attribute) (name "length1"))))) (kind redefinition) (ordinal 0) (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape::length")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 3 36) (end 3 41)) (probe (position 3 36))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Holder::shapes"))) (kind featureTyping) (ordinal 0) (authored-target "Shape")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Shape")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 12 23) (end 12 36)) (probe (position 12 23))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Quantities")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 13 23) (end 13 33)) (probe (position 13 23))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (path (named (kind package) (name "RedefinedMembers")) (named (kind package) (name "Use")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0) (authored-target "Config")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Config")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (range (start 15 27) (end 15 33)) (probe (position 15 27))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Use::Measure::d"))) (kind subsetting) (ordinal 0) (authored-target "length")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_excludes_redefined_features.md") (qualified-name "RedefinedMembers::Quantities::length")))))
    )
  )
)
~~~
