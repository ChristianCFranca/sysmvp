# META
~~~ini
description=The closing brace of a body ends the usage (SysML 2.0 8.2.2.6.2: Usage = UsageDeclaration UsageCompletion), so `:> concerns;` after it (Apollo 11 Purpose/StakeholderPackage.sysml) is another member of the owner, a shorthand usage of no particular kind that may subset any feature. Before the body the clause belongs to the item, and subsetting an action from an item is still reported.
type=file
~~~
# SOURCE
~~~sysml
package ApolloItemSubsettingRepro {
    item def Concern;
    action def Objective;

    part def Stakeholder {
        item concerns[*] : Concern;
        action objectives[*] : Objective;
    }

    part NASA : Stakeholder {
        // Two members: concern1, and a usage without a keyword that subsets concerns.
        item concern1 : Concern {
            doc /* Mission success. */
        } :> concerns;

        // One member: the clause stands before the body, so it is concern2's own.
        item concern2 : Concern :> concerns {
            doc /* Crew safety. */
        }

        // Negative control: an item usage subsetting a feature of another family (action) is
        // still reported.
        item rejected : Concern :> objectives {
            doc /* Not an objective. */
        }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/item_usage_subsetting_after_brace_body.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 22 8) (end 24 9))
        (related-information
          (related
            (uri "memory://snapshot/item_usage_subsetting_after_brace_body.md")
            (range (start 2 4) (end 2 25))
          )
        )
      )
      (diagnostic
        (severity warning)
        (code "incompatible_subset_redefine_kind")
        (source "semantic")
        (range (start 22 35) (end 22 45))
        (related-information
          (related
            (uri "memory://snapshot/item_usage_subsetting_after_brace_body.md")
            (range (start 6 8) (end 6 41))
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
  (document "memory://snapshot/item_usage_subsetting_after_brace_body.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "invalid_usage_type")
        (source "semantic")
        (range (start 22 8) (end 24 9))
        (related-information
          (related
            (uri "memory://snapshot/item_usage_subsetting_after_brace_body.md")
            (range (start 2 4) (end 2 25))
          )
        )
      )
      (diagnostic
        (severity warning)
        (code "incompatible_subset_redefine_kind")
        (source "semantic")
        (range (start 22 35) (end 22 45))
        (related-information
          (related
            (uri "memory://snapshot/item_usage_subsetting_after_brace_body.md")
            (range (start 6 8) (end 6 41))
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
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:ea0702b5a88653d732282667ce453b6afea56d32229b377bde3697978f76acca"))
  (declarations
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Stakeholder")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (kind default-reference) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "concerns")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (kind item) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Concern")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (named (kind item) (name "concern1")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Mission success. "))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind item) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Concern")) (subsetting (reference "concerns")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (named (kind item) (name "concern2")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Crew safety. "))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind item) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Concern")) (subsetting (reference "objectives")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (named (kind item) (name "rejected")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Not an objective. "))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective"))) (kind action-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (kind item) (membership (kind feature) (visibility default)) (facts (multiplicity (lower unbounded) (upper unbounded))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Concern")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (kind kerml-literal-infinity) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite) (multiplicity (lower unbounded) (upper unbounded))) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Objective")))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (kind kerml-multiplicity-range) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (kind kerml-literal-infinity) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (kind featureTyping) (ordinal 0))
      (authored-target "Stakeholder")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (kind featureTyping) (ordinal 0))
      (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind featureTyping) (ordinal 0))
      (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind subsetting) (ordinal 0))
      (authored-target "concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind featureTyping) (ordinal 0))
      (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind subsetting) (ordinal 0))
      (authored-target "objectives")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (kind featureTyping) (ordinal 0))
      (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (kind featureTyping) (ordinal 0))
      (authored-target "Objective")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0))))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1")) (scopes any))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2")) (scopes any))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected")) (scopes any))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")) (source direct))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source inherited) (from (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (scopes any))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1")))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source direct))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2")))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source direct))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source inherited) (from (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (scopes any))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected")))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source direct))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")) (source inherited) (from (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (scopes any))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")) (scopes any))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (source direct))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")) (scopes any))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind item) (name "concerns")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives")))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
      (type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")) (provenance authored))
      (effective-type (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")) (source direct))
      (supertype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")) (scopes any))
      (subtype (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))
    )
    (declaration (id (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part-def) (name "Stakeholder")) (named (kind action) (name "objectives")) (anonymous (kind kerml-multiplicity-range) (ordinal 0)) (anonymous (kind kerml-literal-infinity) (ordinal 0)))))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 9 16) (end 9 27)) (probe (position 9 16))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA"))) (kind featureTyping) (ordinal 0) (authored-target "Stakeholder")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 13 13) (end 13 21)) (probe (position 13 13))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (path (named (kind package) (name "ApolloItemSubsettingRepro")) (named (kind part) (name "NASA")) (anonymous (kind default-reference) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 11 24) (end 11 31)) (probe (position 11 24))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern1"))) (kind featureTyping) (ordinal 0) (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 16 24) (end 16 31)) (probe (position 16 24))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind featureTyping) (ordinal 0) (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 16 35) (end 16 43)) (probe (position 16 35))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::concern2"))) (kind subsetting) (ordinal 0) (authored-target "concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 22 24) (end 22 31)) (probe (position 22 24))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind featureTyping) (ordinal 0) (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 22 35) (end 22 45)) (probe (position 22 35))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::NASA::rejected"))) (kind subsetting) (ordinal 0) (authored-target "objectives")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 5 27) (end 5 34)) (probe (position 5 27))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::concerns"))) (kind featureTyping) (ordinal 0) (authored-target "Concern")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Concern")))))
    )
  )
  (query (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (range (start 6 31) (end 6 40)) (probe (position 6 31))
    (reference (id (source (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Stakeholder::objectives"))) (kind featureTyping) (ordinal 0) (authored-target "Objective")
      (outcome (status resolved) (target (node (document "memory://snapshot/item_usage_subsetting_after_brace_body.md") (qualified-name "ApolloItemSubsettingRepro::Objective")))))
    )
  )
)
~~~
