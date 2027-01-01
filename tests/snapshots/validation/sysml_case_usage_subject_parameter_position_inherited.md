# META
~~~ini
description=SysML 8.3.22.3 validateCaseUsageSubjectParameterPosition ranges over the inherited featureMemberships: a CaseUsage whose definition puts another input ahead of the subject violates it without owning a parameter
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.22.3 validateCaseUsageSubjectParameterPosition
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.22.3:validateCaseUsageSubjectParameterPosition
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package Roles {
    part def Component;

    case def Ordered {
        subject s : Component;
        in ref part other : Component;
    }

    case def Unordered {
        in ref part other : Component;
        subject s : Component;
    }

    // Conforming: the inherited subject comes first.
    case good : Ordered;

    // Invalid: the inherited input precedes the inherited subject.
    case bad : Unordered;
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "subject_member_not_first")
        (source "semantic")
        (range (start 10 8) (end 10 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md")
            (range (start 9 8) (end 9 38))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "subject_member_not_first")
        (source "semantic")
        (range (start 17 4) (end 17 25))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md")
            (range (start 9 8) (end 9 38))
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
  (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "subject_member_not_first")
        (source "semantic")
        (range (start 10 8) (end 10 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md")
            (range (start 9 8) (end 9 38))
          )
        )
      )
      (diagnostic
        (severity error)
        (code "subject_member_not_first")
        (source "semantic")
        (range (start 17 4) (end 17 25))
        (related-information
          (related
            (uri "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md")
            (range (start 9 8) (end 9 38))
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:9e8776ddadd0b8739aa1bc250a61b2c3d3f2baa32e69c19a8ade89f10cb3a779") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered"))) (kind case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference) (direction in)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered"))) (kind case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference) (direction in)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (kind case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Unordered")))))
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (kind case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Ordered")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (kind featureTyping) (ordinal 0))
      (authored-target "Unordered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")))))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (kind featureTyping) (ordinal 0))
      (authored-target "Ordered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other")))
      (featured-by (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s")))
      (featured-by (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other")))
      (featured-by (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s")))
      (featured-by (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good")))
      (type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 5 28) (end 5 37)) (probe (position 5 28))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::other"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 4 20) (end 4 29)) (probe (position 4 20))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered::s"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 9 28) (end 9 37)) (probe (position 9 28))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::other"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 10 20) (end 10 29)) (probe (position 10 20))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered::s"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Component")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 17 15) (end 17 24)) (probe (position 17 15))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::bad"))) (kind featureTyping) (ordinal 0) (authored-target "Unordered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Unordered")))))
    )
  )
  (query (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (range (start 14 16) (end 14 23)) (probe (position 14 16))
    (reference (id (source (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::good"))) (kind featureTyping) (ordinal 0) (authored-target "Ordered")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_case_usage_subject_parameter_position_inherited.md") (qualified-name "Roles::Ordered")))))
    )
  )
)
~~~
