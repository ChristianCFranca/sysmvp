# META
~~~ini
description=A variant publishes the variant keyword of its membership; an enumerated value and an ordinary usage do not
type=generate
libraries=standard
plugin=native:diagram
viewKind=general-view
viewDocument=model.sysml
viewQualifiedName=Options::options
~~~
# SOURCE
## model.sysml
~~~sysml
package Options {
    private import StandardViewDefinitions::*;
    part def Sensor;
    enum def Site { enum airfield; enum harbour; }
    part existing : Sensor;
    part def Station {
        variation part wind : Sensor {
            variant part cup : Sensor;
            variant existing;
        }
        part rain : Sensor;
    }
    view options : GeneralView { expose Options::**; }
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:8e7172bc1524031e90b8e4489c775f055a7efc7f52caff9e89543a63264776ff") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (kind enum-def) (membership (kind owning) (visibility default)) (facts (implied-modifiers abstract variation)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour"))) (kind enum-literal) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Sensor")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers variation) (implied-modifiers abstract)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Sensor") (variation true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0))))) (kind ref) (membership (kind owning) (visibility default) (role variant)) (effective-identification (name "existing") (short-name absent) (provenance variant-reference)) (authored (membership (kind owning) (visibility default) (role variant)) (relationships (subsetting (reference "existing")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (kind part) (membership (kind owning) (visibility default) (role variant)) (authored (membership (kind owning) (visibility default) (role variant)) (relationships (featureTyping (reference "Sensor")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Sensor")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Options")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (kind featureTyping) (ordinal 0))
      (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (kind featureTyping) (ordinal 0))
      (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "existing")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (kind featureTyping) (ordinal 0))
      (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (kind featureTyping) (ordinal 0))
      (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Options")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (variation true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (target (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (target (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::airfield")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site::harbour")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Site")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::subobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (source inherited) (from (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")) (scopes any))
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
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/model.sysml") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 10 20) (end 10 26)) (probe (position 10 20))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::rain"))) (kind featureTyping) (ordinal 0) (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 6 30) (end 6 36)) (probe (position 6 30))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind"))) (kind featureTyping) (ordinal 0) (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 8 20) (end 8 28)) (probe (position 8 20))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind part-def) (name "Station")) (named (kind part) (name "wind")) (anonymous (kind ref) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "existing")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 7 31) (end 7 37)) (probe (position 7 31))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Station::wind::cup"))) (kind featureTyping) (ordinal 0) (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 4 20) (end 4 26)) (probe (position 4 20))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::existing"))) (kind featureTyping) (ordinal 0) (authored-target "Sensor")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options::Sensor")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 12 19) (end 12 30)) (probe (position 12 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "Options::options"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 12 40) (end 12 51)) (probe (position 12 40))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "Options")) (named (kind view) (name "options")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Options")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "Options")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:c10997ed88ad1d9ad4be6cfbbc523ac082c75f7f6dd20dd7e2f1e77dd85aaf16",
  "documents": [
    {
      "uri": "memory://snapshot/model.sysml",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/standard_view_definitions.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        0,
        8,
        0,
        15
      ]
    },
    {
      "document": 0,
      "range": [
        1,
        4,
        1,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        1,
        19,
        1,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        2,
        13,
        2,
        19
      ]
    },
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
        3,
        25,
        3,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        3,
        40,
        3,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        9,
        4,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        4,
        20,
        4,
        26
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
        23,
        6,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        30,
        6,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        25,
        7,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        31,
        7,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        12,
        8,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        20,
        8,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        13,
        10,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        20,
        10,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        9,
        12,
        16
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        19,
        12,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        33,
        12,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        40,
        12,
        51
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Sensor"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Site"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Site::airfield"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Site::harbour"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Station"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Station::rain"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Station::wind"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Station::wind::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::Station::wind::cup"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::existing"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::options"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Options::options::"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "StandardViewDefinitions"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "StandardViewDefinitions::GeneralView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Import",
      "ownerQualifiedName": "Options",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ReferenceUsage",
      "ownerQualifiedName": "Options::Station::wind",
      "source": 14,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Expose",
      "ownerQualifiedName": "Options::options",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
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
      "ordinal": 3,
      "relationshipKind": "noncomposite-membership",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "namespaceImport",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "noncomposite-membership",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "noncomposite-membership",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "noncomposite-membership",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "noncomposite-membership",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "noncomposite-membership",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 15,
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
      "ordinal": 17,
      "relationshipKind": "subsetting",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "subsetting",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "typing",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "typing",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "typing",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "typing",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "viewExpose",
      "source": 13
    }
  ],
  "selectedView": {
    "reference": 12,
    "kind": "general-view",
    "name": "options",
    "source": 18
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 4,
        "provenance": "authored",
        "reference": 19,
        "source": 0,
        "target": 4
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 18,
        "origin": 2,
        "provenance": "authored",
        "reference": 23,
        "source": 0,
        "target": 2
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 3,
        "provenance": "authored",
        "reference": 44,
        "source": 2,
        "target": 3
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 7,
        "origin": 1,
        "provenance": "authored",
        "reference": 24,
        "source": 0,
        "target": 1
      },
      {
        "kind": "typing",
        "navigation": 8,
        "origin": 1,
        "provenance": "authored",
        "reference": 42,
        "source": 1,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 5,
        "provenance": "authored",
        "reference": 20,
        "source": 0,
        "target": 5
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 6,
        "provenance": "authored",
        "reference": 26,
        "source": 5,
        "target": 6
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 7,
        "provenance": "implied",
        "reference": 29,
        "source": 6,
        "target": 7
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 5,
        "origin": 8,
        "provenance": "authored",
        "reference": 27,
        "source": 5,
        "target": 8
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 5,
        "origin": 9,
        "provenance": "implied",
        "reference": 28,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 10,
        "provenance": "authored",
        "reference": 21,
        "source": 0,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 11,
        "provenance": "authored",
        "reference": 22,
        "source": 0,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 16,
        "origin": 12,
        "provenance": "authored",
        "reference": 30,
        "source": 11,
        "target": 12
      },
      {
        "kind": "typing",
        "navigation": 17,
        "origin": 12,
        "provenance": "authored",
        "reference": 32,
        "source": 12,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 13,
        "provenance": "authored",
        "reference": 31,
        "source": 11,
        "target": 13
      },
      {
        "kind": "typing",
        "navigation": 11,
        "origin": 13,
        "provenance": "authored",
        "reference": 36,
        "source": 13,
        "target": 10
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 14,
        "origin": 14,
        "provenance": "authored",
        "reference": 35,
        "source": 13,
        "target": 14
      },
      {
        "kind": "subsetting",
        "navigation": 15,
        "origin": 14,
        "provenance": "authored",
        "reference": 38,
        "source": 14,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 15,
        "provenance": "authored",
        "reference": 34,
        "source": 13,
        "target": 15
      },
      {
        "kind": "typing",
        "navigation": 13,
        "origin": 15,
        "provenance": "authored",
        "reference": 40,
        "source": 15,
        "target": 10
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
            "kind": "parts",
            "members": [
              1
            ],
            "provenance": "direct"
          },
          {
            "kind": "views",
            "members": [
              2
            ],
            "provenance": "direct"
          },
          {
            "kind": "members",
            "members": [
              10,
              5,
              11
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Package",
        "multiplicity": null,
        "name": "Options",
        "notationRole": "namespace",
        "owner": null,
        "presentationKey": "p:e63502dc43b978419d4845e6483677731e9759aaf8ede7c464bdabe56b551c3f",
        "reference": 0,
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
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "existing",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8676688ade14e9e83935919d521cca8c660908f6938df26ca41b180a06baacdf",
        "reference": 11,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Sensor",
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
        "metaclass": "ViewUsage",
        "multiplicity": null,
        "name": "options",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:71c31d41f1db470e66b6be4c64da52aa821dd2fcec9b443400bf80ceed2080eb",
        "reference": 12,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "GeneralView",
              "reference": 15
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Expose",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 2,
        "presentationKey": "p:7693ac3d201e384b8b10a2e95368bcd8ffef8bdd75bc02543510ec73fa8c2dc9",
        "reference": 18,
        "source": 20,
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
        "metaclass": "Import",
        "multiplicity": null,
        "name": null,
        "notationRole": "namespace",
        "owner": 0,
        "presentationKey": "p:e7083bc0a5dfaa3d35e667231dcf2743dc81c690e974fbf1581238649f384c84",
        "reference": 16,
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
              8,
              6
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationDefinition",
        "multiplicity": null,
        "name": "Site",
        "notationRole": "definition",
        "owner": 0,
        "presentationKey": "p:6715ad2dad0c2f3b9565fceef4764854382fef2128e65635bee38fc6f92a8dc9",
        "reference": 3,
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
              7
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "harbour",
        "notationRole": "usage",
        "owner": 5,
        "presentationKey": "p:2ff4cd53536d1c622a477c4bac2045cbd147bcbc007f3be25afdefcc527fefb8",
        "reference": 5,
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
        "name": "harbour",
        "notationRole": "usage",
        "owner": 6,
        "presentationKey": "p:f0f058ea2149c41d544e815f649fec61c987ba5899c09a1c15d5475950ad787a",
        "reference": 5,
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
              9
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "EnumerationUsage",
        "multiplicity": null,
        "name": "airfield",
        "notationRole": "usage",
        "owner": 5,
        "presentationKey": "p:2cf1449b0ebae48099bd4161faf091a4951c5c36fca054f98b562facf06fdef5",
        "reference": 4,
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
        "name": "airfield",
        "notationRole": "usage",
        "owner": 8,
        "presentationKey": "p:56827d064e42da52872aa4a6fe908042f28f743d20a984915e83a532e6285b8b",
        "reference": 4,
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
        "metaclass": "PartDefinition",
        "multiplicity": null,
        "name": "Sensor",
        "notationRole": "definition",
        "owner": 0,
        "presentationKey": "p:a18c36152db73a16604f6ed199233e690e90c1c709f917cf662480ab2e51bc23",
        "reference": 2,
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
            "kind": "parts",
            "members": [
              13,
              12
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartDefinition",
        "multiplicity": null,
        "name": "Station",
        "notationRole": "definition",
        "owner": 0,
        "presentationKey": "p:52dac5311b4580a56e453185d0603cdafff84275535224817c2bef4d479e42d9",
        "reference": 6,
        "source": 9,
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
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "rain",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:1f5fe67d828b7ff6d18d29b5b9adebc43efc5a54b7f2973eab46916667af2585",
        "reference": 7,
        "source": 16,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Sensor",
              "reference": 2
            }
          ]
        }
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
            "kind": "parts",
            "members": [
              15
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "declarationPrefix": [
          "variation"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "wind",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:10250a8d3fa1c259961aa2f89a09b550a046cf2b917145d0ed25b9c313329db9",
        "reference": 8,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Sensor",
              "reference": 2
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "variant"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "existing",
        "nameIsImplied": true,
        "notationRole": "reference-usage",
        "owner": 13,
        "presentationKey": "p:a2c8ced816a41a391dc5cae2d5affe0a60a0f3aae687d23e7c46449c4278ed03",
        "reference": 17,
        "source": 14,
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
          "variant"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "cup",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:fc2714509f8622e82a79db20a7c830dad9e9d06f93c295c1cb9e1406bedbfbf0",
        "reference": 10,
        "source": 12,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Sensor",
              "reference": 2
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "namespaceImport",
        "navigation": 2,
        "provenance": "authored",
        "reference": 25,
        "source": 4,
        "target": {
          "reference": 14,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 19,
        "provenance": "authored",
        "reference": 45,
        "source": 2,
        "target": {
          "reference": 15,
          "status": "resolved"
        }
      },
      {
        "kind": "viewExpose",
        "navigation": 21,
        "provenance": "authored",
        "reference": 46,
        "source": 3,
        "target": {
          "node": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 8,
        "provenance": "authored",
        "reference": 43,
        "source": 1,
        "target": {
          "node": 10,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 17,
        "provenance": "authored",
        "reference": 33,
        "source": 12,
        "target": {
          "node": 10,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 11,
        "provenance": "authored",
        "reference": 37,
        "source": 13,
        "target": {
          "node": 10,
          "status": "resolved"
        }
      },
      {
        "kind": "subsetting",
        "navigation": 15,
        "provenance": "authored",
        "reference": 39,
        "source": 14,
        "target": {
          "node": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 13,
        "provenance": "authored",
        "reference": 41,
        "source": 15,
        "target": {
          "node": 10,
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
