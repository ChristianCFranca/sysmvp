# META
~~~ini
description=SysML IncludeUseCaseUsage: the included use case resolves in the scope of the including case, so a sibling use case usage is found; SysML 8.3.23 validateIncludeUseCaseUsageReference
specification=OMG SysML 2.0 Language (formal/26-03-02)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
validation_rule=SysML 8.3.23 validateIncludeUseCaseUsageReference
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=sysml-2.0:8.3.23:validateIncludeUseCaseUsageReference
type=file
~~~
# SOURCE
~~~sysml
package Missions {
    part def Drone;
    use case def Mission {
        subject drone : Drone;
        use case takeOff;
        // Conforming: the included use case is a sibling of the include. The include has a name of
        // its own, because an unnamed one would repeat the name `takeOff`.
        include use case departure references takeOff;
    }
    use case flight {
        use case land;
        include use case arrival references land;
    }
    action fly;
    use case def Survey {
        // Violating: the include names an action, not a use case.
        include fly;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_include_use_case_scope.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 16 16) (end 16 19))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_scope.md")
            (range (start 13 4) (end 13 15))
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
  (document "memory://snapshot/sysml_include_use_case_scope.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "use_case_include_invalid_target")
        (source "semantic")
        (range (start 16 16) (end 16 19))
        (related-information
          (related
            (uri "memory://snapshot/sysml_include_use_case_scope.md")
            (range (start 13 4) (end 13 15))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:b047277102eeab4224789e2fb98df8d29e695c014c9acd07d9f1108db05e2a5c"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "takeOff")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Drone")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Survey"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (kind use-case) (membership (kind feature) (visibility default)) (effective-identification (name "fly") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "fly")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "land")))))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "takeOff")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (kind featureTyping) (ordinal 0))
      (authored-target "Drone")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "fly")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly")))))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "land")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land")))))
  )
  (relationships
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Survey"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land"))) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission")))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission")))
      (type (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Survey")))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight")))
      (supertype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land")))
      (featured-by (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly")))
      (subtype (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0)))) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_include_use_case_scope.md") (range (start 7 46) (end 7 53)) (probe (position 7 46))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::departure"))) (kind referenceSubsetting) (ordinal 0) (authored-target "takeOff")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::takeOff")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_scope.md") (range (start 3 24) (end 3 29)) (probe (position 3 24))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Mission::drone"))) (kind featureTyping) (ordinal 0) (authored-target "Drone")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::Drone")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_scope.md") (range (start 16 16) (end 16 19)) (probe (position 16 16))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (path (named (kind package) (name "Missions")) (named (kind use-case-def) (name "Survey")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "fly")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::fly")))))
    )
  )
  (query (document "memory://snapshot/sysml_include_use_case_scope.md") (range (start 11 44) (end 11 48)) (probe (position 11 44))
    (reference (id (source (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::arrival"))) (kind referenceSubsetting) (ordinal 0) (authored-target "land")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_include_use_case_scope.md") (qualified-name "Missions::flight::land")))))
    )
  )
)
~~~
