# META
~~~ini
description=SysML 8.3.25.2 validateIncludeUseCaseUsageReference requires the featureTarget of the referencedFeature of an IncludeUseCaseUsage ownedReferenceSubsetting to be a UseCaseUsage
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=8.3.25.2 validateIncludeUseCaseUsageReference
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.25.2:validateIncludeUseCaseUsageReference
type=file
~~~
# SOURCE
~~~sysml
package UseCases {
    part def Component;
    package Library {
        use case operate;
        part other : Component;
    }
    use case def Main {
        subject 'item' : Component;

        // Conforming: the included feature is a use case usage.
        include Library::operate;

        // Invalid: the included feature is a part usage, not a use case usage.
        include Library::other;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_include_use_case_usage_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 13 16) (end 13 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_usage_reference.md")
            (range (start 4 8) (end 4 31))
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
  (document "memory://snapshot/sysml_include_use_case_usage_reference.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 13 16) (end 13 30))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_usage_reference.md")
            (range (start 4 8) (end 4 31))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:6d4a04e1afecf899a91a663dcbc0b3ccd5ecfb87a1fe722aa1055c274b538366"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (kind use-case) (membership (kind feature) (visibility default)) (effective-identification (name "operate") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "Library::operate")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (kind use-case) (membership (kind feature) (visibility default)) (effective-identification (name "other") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "Library::other")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Component")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "Library::operate")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "Library::other")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (kind featureTyping) (ordinal 0))
      (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other")))
      (type (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main")))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main")))
      (effective-type (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (source inherited) (from (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main")))
      (type (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (range (start 4 21) (end 4 30)) (probe (position 4 21))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (range (start 10 16) (end 10 32)) (probe (position 10 16))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "Library::operate")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::operate")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (range (start 13 16) (end 13 30)) (probe (position 13 16))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (path (named (kind package) (name "UseCases")) (named (kind use-case-def) (name "Main")) (anonymous (kind use-case) (ordinal 1))))) (kind referenceSubsetting) (ordinal 0) (authored-target "Library::other")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Library::other")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (range (start 7 25) (end 7 34)) (probe (position 7 25))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Main::item"))) (kind featureTyping) (ordinal 0) (authored-target "Component")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_usage_reference.md") (qualified-name "UseCases::Component")))))
    )
  )
)
~~~
