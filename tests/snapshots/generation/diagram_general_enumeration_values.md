# META
~~~ini
description=An enumeration value is typed by its enumeration, so its features are the enumeration's values again; the General View presents each value of an enumeration-typed feature once, with only its own cycle-closing occurrence beneath it, instead of every ordering of the values (factorial in their number), issue #476
type=generate
libraries=standard
plugin=native:diagram
viewKind=general-view
viewDocument=model.sysml
viewQualifiedName=Product::breakdown
require_no_diagnostics=true
require_complete_publication=true
~~~
# SOURCE
## model.sysml
~~~sysml
package Product {
    private import StandardViewDefinitions::*;
    enum def Mode {
        enum idle;
        enum cleaning;
        enum docking;
        enum charging;
        enum fault;
        enum paused;
        enum mapping;
        enum returning;
    }
    attribute def Status { attribute mode : Mode; }
    part def Robot { attribute status : Status; }
    part robot : Robot;
    view breakdown : GeneralView { expose robot; }
}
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:1c5f45da218e86c20d2aa026fb5bde55f85fe164b43e67c707944ac7a566773c") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (kind enum-def) (membership (kind owning) (visibility default)) (facts (implied-modifiers abstract variation)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Status")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Mode")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "robot")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Robot")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (kind featureTyping) (ordinal 0))
      (authored-target "Status")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (kind featureTyping) (ordinal 0))
      (authored-target "Mode")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "robot")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (kind featureTyping) (ordinal 0))
      (authored-target "Robot")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::charging")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::cleaning")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::docking")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::fault")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::idle")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::mapping")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::paused")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode::returning")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")) (scopes any))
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
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/model.sysml") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 13 40) (end 13 46)) (probe (position 13 40))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot::status"))) (kind featureTyping) (ordinal 0) (authored-target "Status")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 12 44) (end 12 48)) (probe (position 12 44))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Status::mode"))) (kind featureTyping) (ordinal 0) (authored-target "Mode")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Mode")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 15 21) (end 15 32)) (probe (position 15 21))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::breakdown"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 15 42) (end 15 47)) (probe (position 15 42))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Product")) (named (kind view) (name "breakdown")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "robot")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 14 17) (end 14 22)) (probe (position 14 17))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Product::robot"))) (kind featureTyping) (ordinal 0) (authored-target "Robot")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Product::Robot")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:de05d159f3d72da3e5ed6f91c95b45d36a80e7e3d7b7fafb8c945a33c0d3c2bc",
  "documents": [
    {
      "uri": "memory://snapshot/model.sysml",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        3,
        13,
        3,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        13,
        4,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        13,
        5,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        13,
        6,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        13,
        7,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        13,
        8,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        13,
        9,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        13,
        10,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        37,
        12,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        44,
        12,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        31,
        13,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        40,
        13,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        9,
        14,
        14
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        17,
        14,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        9,
        15,
        18
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::charging"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::cleaning"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::docking"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::fault"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::idle"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::mapping"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::paused"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Mode::returning"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Robot"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Robot::status"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Status"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::Status::mode"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::breakdown"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Product::robot"
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "noncomposite-membership",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "noncomposite-membership",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "noncomposite-membership",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "noncomposite-membership",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "noncomposite-membership",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "noncomposite-membership",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "noncomposite-membership",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "noncomposite-membership",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "noncomposite-membership",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "typing",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "noncomposite-membership",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "noncomposite-membership",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 14
    }
  ],
  "selectedView": {
    "reference": 13,
    "kind": "general-view",
    "name": "breakdown",
    "source": 14
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "noncomposite-membership",
        "navigation": 10,
        "origin": 1,
        "provenance": "implied",
        "reference": 34,
        "source": 0,
        "target": 1
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 8,
        "origin": 2,
        "provenance": "implied",
        "reference": 23,
        "source": 1,
        "target": 2
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 3,
        "provenance": "implied",
        "reference": 25,
        "source": 2,
        "target": 3
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 4,
        "provenance": "implied",
        "reference": 19,
        "source": 3,
        "target": 4
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 4,
        "origin": 5,
        "provenance": "implied",
        "reference": 26,
        "source": 2,
        "target": 5
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 4,
        "origin": 6,
        "provenance": "implied",
        "reference": 18,
        "source": 5,
        "target": 6
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 5,
        "origin": 7,
        "provenance": "implied",
        "reference": 27,
        "source": 2,
        "target": 7
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 5,
        "origin": 8,
        "provenance": "implied",
        "reference": 21,
        "source": 7,
        "target": 8
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 9,
        "provenance": "implied",
        "reference": 28,
        "source": 2,
        "target": 9
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 10,
        "provenance": "implied",
        "reference": 17,
        "source": 9,
        "target": 10
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 11,
        "provenance": "implied",
        "reference": 29,
        "source": 2,
        "target": 11
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 12,
        "provenance": "implied",
        "reference": 20,
        "source": 11,
        "target": 12
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 3,
        "origin": 13,
        "provenance": "implied",
        "reference": 30,
        "source": 2,
        "target": 13
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 3,
        "origin": 14,
        "provenance": "implied",
        "reference": 15,
        "source": 13,
        "target": 14
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 1,
        "origin": 15,
        "provenance": "implied",
        "reference": 31,
        "source": 2,
        "target": 15
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 1,
        "origin": 16,
        "provenance": "implied",
        "reference": 16,
        "source": 15,
        "target": 16
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 7,
        "origin": 17,
        "provenance": "implied",
        "reference": 32,
        "source": 2,
        "target": 17
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 7,
        "origin": 18,
        "provenance": "implied",
        "reference": 22,
        "source": 17,
        "target": 18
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
              1
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "robot",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:939128c8ef8f339f58c6f83b3943b611e8db650727d097024cdeaa55aeb5969e",
        "reference": 14,
        "source": 12,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Robot",
              "reference": 9
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              2
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "status",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:33943bbb0d5f451ab29c991243ca4b89cfd39092ea4f3e115cd24e6c75d82e7c",
        "reference": 10,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Status",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              3,
              15,
              9,
              13,
              5,
              7,
              11,
              17
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AttributeUsage",
        "multiplicity": null,
        "name": "mode",
        "notationRole": "usage",
        "owner": 1,
        "presentationKey": "p:acc077303c62598e6af470430f034d91fece9a68c6745e05c39610acc68f4336",
        "reference": 12,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Mode",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              4
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "idle",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:0609ec7c7145ec1891107d0c6847f24c90536b898ab957ed1bba7518095aa61f",
        "reference": 5,
        "source": 0,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "idle",
        "notationRole": "usage",
        "owner": 3,
        "presentationKey": "p:86c2b78d6486d2e7bd23259696566889f902a94a29648f9fef99b25a83395a0d",
        "reference": 5,
        "source": 0,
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
              6
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "fault",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:9f3e8a6978e7353deed35f13e5413072040e788e0ca6e1ce526bf4ed82f8d3ee",
        "reference": 4,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "fault",
        "notationRole": "usage",
        "owner": 5,
        "presentationKey": "p:fc7a2eb5cf2949cf67c42c02e85f7cbc1bf052758f923cced136d34dcd906585",
        "reference": 4,
        "source": 4,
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
              8
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "paused",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:4274692ce8c1bb53b03dbc2fa4cbf4f256d3ba78b52f81cae0ad6fa14479d372",
        "reference": 7,
        "source": 5,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "paused",
        "notationRole": "usage",
        "owner": 7,
        "presentationKey": "p:ce0dc2d416b26047c3125ae54f18b715ca7dab8aa8ee2751c6dc3302df692117",
        "reference": 7,
        "source": 5,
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
              10
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "docking",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:5c2963c78fb15d0073a88f208edda0560fe38b9dc7fda3845daa0d3f7a36dfd8",
        "reference": 3,
        "source": 2,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "docking",
        "notationRole": "usage",
        "owner": 9,
        "presentationKey": "p:1b28e02aa91e14914ff0771df0eaed5615edc1a3da7fdad9377a88e76785ef43",
        "reference": 3,
        "source": 2,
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
              12
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "mapping",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:1a5f2e6a3d9c974486cf4990ed588b03561051a4aad1da26a7a9f3d24ecdca62",
        "reference": 6,
        "source": 6,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "mapping",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:95cf13a473c3bb5dfb54d46ad9bcc46551008a032da71e76b662eacc04355c89",
        "reference": 6,
        "source": 6,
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
              14
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "charging",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:f729decddb2e8336ae5a7cb2c0764f2dc7ddc49d26cbc0598210f0df0615715c",
        "reference": 1,
        "source": 3,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "charging",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:11311a9e591c273ae8d933fa4acb2be192239c352cc44b3925a9c91ce92485c8",
        "reference": 1,
        "source": 3,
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
              16
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "cleaning",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:a193e5d131d72cfcd31747ca4a2a8468b418396a7e5f5e43aa889acfcfdb6e99",
        "reference": 2,
        "source": 1,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "cleaning",
        "notationRole": "usage",
        "owner": 15,
        "presentationKey": "p:0b73d8e85b7ce0ce1a5771dc9e65e16c138a4d56748240eb93d9028361115736",
        "reference": 2,
        "source": 1,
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
              18
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "returning",
        "notationRole": "usage",
        "owner": 2,
        "presentationKey": "p:e27637bb476babe38e7b52f35255845f65b71c37375fe75a38b651c115096d73",
        "reference": 8,
        "source": 7,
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
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "returning",
        "notationRole": "usage",
        "owner": 17,
        "presentationKey": "p:b99235f8ea397f68541d5210a8215215656008faada058b6a980d70e15b3f49e",
        "reference": 8,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 13,
        "provenance": "authored",
        "reference": 35,
        "source": 0,
        "target": {
          "reference": 9,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 11,
        "provenance": "authored",
        "reference": 24,
        "source": 1,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 33,
        "source": 2,
        "target": {
          "reference": 0,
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
