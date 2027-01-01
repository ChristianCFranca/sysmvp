# META
~~~ini
description=A calculation that owns a result does not inherit its general's result by name, but can still redefine it
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=checkFeatureResultRedefinition: an owned result redefines each supertype's result, and inheritedMemberships exclude redefined features (8.3.3.3.4, 8.3.3.1)
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package P {
    attribute def T;
    calc def C { return T; }
    calc c : C {
        return r : T;
    }
    calc d : C {
        return :>> T;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/calc_result_not_inherited_by_name.md"
    (diagnostics
    )
  )
)
~~~
# EXPECTED SEMANTICS
~~~sexpr
(fixture-semantics
  (relationship
    (kind feature_typing)
    (source "P::c::r")
    (target "P::T")
    (provenance authored)
    (outcome resolved))
  (relationship
    (kind redefinition)
    (source (anonymous (owner "P::d") (kind ReferenceUsage) (ordinal 0)))
    (target "P::C::T")
    (provenance authored)
    (outcome resolved)))
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/calc_result_not_inherited_by_name.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:51080cce21b8f9faec08f1f47092482defcf8e9314535356e4f6d8f2b9dc5add") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C"))) (kind calc-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T"))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (kind calc) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "C")))))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)) (authored (membership (kind feature) (visibility default) (role return-parameter)) (relationships (featureTyping (reference "T")))))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (kind calc) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "C")))))
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)) (effective-identification (name "T") (short-name absent) (provenance first-redefinition)) (authored (membership (kind feature) (visibility default) (role return-parameter)) (relationships (redefinition (reference "T")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (kind featureTyping) (ordinal 0))
      (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (kind featureTyping) (ordinal 0))
      (authored-target "T")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")))))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (kind featureTyping) (ordinal 0))
      (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (kind redefinition) (ordinal 0))
      (authored-target "T")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (kind redefinition) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T"))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c")) (scopes any))
      (subtype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T")))
      (featured-by (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
      (subtype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r")) (scopes any feature))
      (subtype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c")))
      (type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (provenance authored))
      (effective-type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r")))
      (featured-by (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c")))
      (type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")) (provenance authored))
      (effective-type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T")) (scopes any feature))
      (supertype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d")))
      (type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (provenance authored))
      (effective-type (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/calc_result_not_inherited_by_name.md") (range (start 3 13) (end 3 14)) (probe (position 3 13))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c"))) (kind featureTyping) (ordinal 0) (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))))
    )
  )
  (query (document "memory://snapshot/calc_result_not_inherited_by_name.md") (range (start 4 19) (end 4 20)) (probe (position 4 19))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::c::r"))) (kind featureTyping) (ordinal 0) (authored-target "T")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::T")))))
    )
  )
  (query (document "memory://snapshot/calc_result_not_inherited_by_name.md") (range (start 6 13) (end 6 14)) (probe (position 6 13))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::d"))) (kind featureTyping) (ordinal 0) (authored-target "C")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C")))))
    )
  )
  (query (document "memory://snapshot/calc_result_not_inherited_by_name.md") (range (start 7 19) (end 7 20)) (probe (position 7 19))
    (reference (id (source (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (path (named (kind package) (name "P")) (named (kind calc) (name "d")) (anonymous (kind parameter) (ordinal 0))))) (kind redefinition) (ordinal 0) (authored-target "T")
      (outcome (status resolved) (target (node (document "memory://snapshot/calc_result_not_inherited_by_name.md") (qualified-name "P::C::T")))))
    )
  )
)
~~~
