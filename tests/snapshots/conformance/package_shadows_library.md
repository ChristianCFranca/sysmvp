# META
~~~ini
description=Modeling guidance package_shadows_library: a workspace package named like a standard library root package that the workspace reaches by that name hides the library one when a reference that wanted the library fails through it (a qualified name or a simple name after a `*` import); a same-named package whose references all find what they ask for is not reported
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package Vehicle {
    package ISQ {
        attribute def Local;
    }
    private import ISQ::*;
    attribute mass : MassValue;
    package Requirements {
        requirement def Range;
    }
    package Quantities {
        attribute def Local;
    }
    attribute speed : Quantities::ScalarQuantityValue;
    package Parts {
        part def Wheel;
    }
    part spare : Parts::Wheel;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/package_shadows_library.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 1 4) (end 3 5))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/isq.md")
            (range (start 0 0) (end 41 1))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 5 21) (end 5 30))
      )
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 9 4) (end 11 5))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/quantities.md")
            (range (start 0 0) (end 106 1))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 12 22) (end 12 53))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/package_shadows_library.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 1 4) (end 3 5))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/isq.md")
            (range (start 0 0) (end 41 1))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 5 21) (end 5 30))
      )
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 9 4) (end 11 5))
        (related-information
          (related
            (uri "memory://snapshot/sysml.library/quantities.md")
            (range (start 0 0) (end 106 1))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 12 22) (end 12 53))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:5b4974ed54a4a2a6a005a03d5a14d635bf68b1d6ee15e2894471279bcf3b9be3") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (path (named (kind package) (name "Vehicle")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "ISQ") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ::Local"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Quantities"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Quantities::Local"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Requirements"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Requirements::Range"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::mass"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "MassValue")))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Parts::Wheel")))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::speed"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Quantities::ScalarQuantityValue")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (path (named (kind package) (name "Vehicle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "ISQ")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ")))))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::mass"))) (kind featureTyping) (ordinal 0))
      (authored-target "MassValue")
      (outcome (status unresolved)))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (kind featureTyping) (ordinal 0))
      (authored-target "Parts::Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")))))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::speed"))) (kind featureTyping) (ordinal 0))
      (authored-target "Quantities::ScalarQuantityValue")
      (outcome (status unresolved)))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (target (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ::Local"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Quantities::Local"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Requirements::Range"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::mass"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::speed"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ::Local")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Quantities::Local")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Requirements::Range")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::mass")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare")))
      (type (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")) (provenance authored))
      (effective-type (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::speed")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/package_shadows_library.md") (range (start 4 19) (end 4 25)) (probe (position 4 19))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (path (named (kind package) (name "Vehicle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "ISQ")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::ISQ")))))
    )
  )
  (query (document "memory://snapshot/package_shadows_library.md") (range (start 5 21) (end 5 30)) (probe (position 5 21))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::mass"))) (kind featureTyping) (ordinal 0) (authored-target "MassValue")
      (outcome (status unresolved)))
    )
  )
  (query (document "memory://snapshot/package_shadows_library.md") (range (start 16 17) (end 16 29)) (probe (position 16 17))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::spare"))) (kind featureTyping) (ordinal 0) (authored-target "Parts::Wheel")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::Parts::Wheel")))))
    )
  )
  (query (document "memory://snapshot/package_shadows_library.md") (range (start 12 22) (end 12 53)) (probe (position 12 22))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library.md") (qualified-name "Vehicle::speed"))) (kind featureTyping) (ordinal 0) (authored-target "Quantities::ScalarQuantityValue")
      (outcome (status unresolved)))
    )
  )
)
~~~
