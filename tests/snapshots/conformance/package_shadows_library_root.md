# META
~~~ini
description=Modeling guidance package_shadows_library also covers a top-level workspace package named like a standard library root package: the workspace root hides the library one everywhere, and a reference that wanted the library (a simple name after a `*` import, or a qualified name) fails through it; the hidden standard package is still admitted so the guidance can name it, and it resolves nothing
libraries=standard
type=file
~~~
# SOURCE
~~~sysml
package Quantities {
    attribute def Local;
}
package Model {
    private import Quantities::*;
    attribute local : Local;
    attribute value : TensorQuantityValue;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/package_shadows_library_root.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 0 0) (end 2 1))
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
        (range (start 6 22) (end 6 41))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/package_shadows_library_root.md"
    (diagnostics
      (diagnostic
        (severity warning)
        (code "package_shadows_library")
        (source "semantic")
        (range (start 0 0) (end 2 1))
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
        (range (start 6 22) (end 6 41))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:4dfa385cd8ff221a059a72278a732baa9549aa29f5add89dfed5879de9125527") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (path (named (kind package) (name "Model")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Quantities") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Local")))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::value"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "TensorQuantityValue")))))
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local"))) (kind attribute-def) (membership (kind owning) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (path (named (kind package) (name "Model")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Quantities")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities")))))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (kind featureTyping) (ordinal 0))
      (authored-target "Local")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")))))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::value"))) (kind featureTyping) (ordinal 0))
      (authored-target "TensorQuantityValue")
      (outcome (status unresolved)))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (target (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::value"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local")))
      (type (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")) (provenance authored))
      (effective-type (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::value")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/package_shadows_library_root.md") (range (start 4 19) (end 4 32)) (probe (position 4 19))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (path (named (kind package) (name "Model")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Quantities")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities")))))
    )
  )
  (query (document "memory://snapshot/package_shadows_library_root.md") (range (start 5 22) (end 5 27)) (probe (position 5 22))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::local"))) (kind featureTyping) (ordinal 0) (authored-target "Local")
      (outcome (status resolved) (target (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Quantities::Local")))))
    )
  )
  (query (document "memory://snapshot/package_shadows_library_root.md") (range (start 6 22) (end 6 41)) (probe (position 6 22))
    (reference (id (source (node (document "memory://snapshot/package_shadows_library_root.md") (qualified-name "Model::value"))) (kind featureTyping) (ordinal 0) (authored-target "TensorQuantityValue")
      (outcome (status unresolved)))
    )
  )
)
~~~
