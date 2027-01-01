# META
~~~ini
description=A use case has the objective of its definition unless it declares its own, and the one every case has from the library says nothing
type=generate
libraries=standard
plugin=native:diagram
viewKind=general-view
viewDocument=diagram_use_case_inherited_objective.md
viewQualifiedName=Kiosks::useCases
~~~
# SOURCE
~~~sysml
package Kiosks {
    private import StandardViewDefinitions::*;
    use case def BuyTicket {
        objective { doc /* The buyer holds a valid ticket. */ }
    }
    use case def BuyAtNight :> BuyTicket;
    use case buyTicket : BuyAtNight;
    use case renewPass : BuyTicket {
        objective { doc /* The buyer holds a renewed pass. */ }
    }
    use case def Refund { objective; }
    use case refund : Refund;
    use case restart;
    view useCases : GeneralView {
        expose buyTicket;
        expose renewPass;
        expose refund;
        expose restart;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_use_case_inherited_objective.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:5f7586c2edcf68168cccebee6c5b1abf15c95a25a9cc32167eb3ee8b2e7e4f59") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (kind use-case-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "BuyTicket")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind use-case-def) (name "BuyTicket")) (named (kind objective-requirement) (name "objective")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer holds a valid ticket. "))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BuyAtNight")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Refund")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BuyTicket")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind use-case) (name "renewPass")) (named (kind objective-requirement) (name "objective")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer holds a renewed pass. "))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GeneralView")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "buyTicket")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "renewPass")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "refund")))))
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "restart")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (kind specialization) (ordinal 0))
      (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (kind featureTyping) (ordinal 0))
      (authored-target "BuyAtNight")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (kind featureTyping) (ordinal 0))
      (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (kind featureTyping) (ordinal 0))
      (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0))
      (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "buyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "renewPass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0))
      (authored-target "refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund")))))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0))
      (authored-target "restart")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (kind specialization) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective")))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj")) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund::objective")))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket")))
      (type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")) (scopes any))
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
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund")))
      (type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")) (scopes any))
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
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass")))
      (type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")) (scopes any))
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
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass::objective")))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket::objective")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases")))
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
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3)))))
      (featured-by (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 5 31) (end 5 40)) (probe (position 5 31))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight"))) (kind specialization) (ordinal 0) (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 6 25) (end 6 35)) (probe (position 6 25))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket"))) (kind featureTyping) (ordinal 0) (authored-target "BuyAtNight")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyAtNight")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 11 22) (end 11 28)) (probe (position 11 22))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund"))) (kind featureTyping) (ordinal 0) (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::Refund")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 7 25) (end 7 34)) (probe (position 7 25))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass"))) (kind featureTyping) (ordinal 0) (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::BuyTicket")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 13 20) (end 13 31)) (probe (position 13 20))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0) (authored-target "GeneralView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GeneralView")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 14 15) (end 14 24)) (probe (position 14 15))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "buyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::buyTicket")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 15 15) (end 15 24)) (probe (position 15 15))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "renewPass")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::renewPass")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 16 15) (end 16 21)) (probe (position 16 15))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0) (authored-target "refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::refund")))))
    )
  )
  (query (document "memory://snapshot/diagram_use_case_inherited_objective.md") (range (start 17 15) (end 17 22)) (probe (position 17 15))
    (reference (id (source (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0) (authored-target "restart")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_use_case_inherited_objective.md") (qualified-name "Kiosks::restart")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:91c9d84743db490cadbbd8c5c9a46f625f0621b6322571b4923b13e5b2df98c2",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_use_case_inherited_objective.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        6,
        13,
        6,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        25,
        6,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        13,
        7,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        25,
        7,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        13,
        11,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        22,
        11,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        13,
        12,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        9,
        13,
        17
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::BuyAtNight"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::BuyTicket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Refund"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::buyTicket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::refund"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::renewPass"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::restart"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases"
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "typing",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "typing",
      "source": 5
    }
  ],
  "selectedView": {
    "reference": 7,
    "kind": "general-view",
    "name": "useCases",
    "source": 7
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [],
    "exposedRoots": [
      0,
      1,
      2,
      3
    ],
    "kind": "general-view",
    "metadata": {
      "roots": [
        0,
        1,
        2,
        3
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "refund",
        "notationRole": "usage",
        "objective": "objective",
        "objectiveIsInherited": true,
        "objectiveIsName": true,
        "owner": null,
        "presentationKey": "p:ac27c285eb8df2eb58f2e5f59656992ee02c712a9647a1f566c8a06c5ccf0725",
        "reference": 4,
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Refund",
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "restart",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:f66d926e041edd0b55b54cc0de366bf9ca7e292cd49b86ae533ed80bfbc94875",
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "buyTicket",
        "notationRole": "usage",
        "objective": "The buyer holds a valid ticket.",
        "objectiveIsInherited": true,
        "owner": null,
        "presentationKey": "p:4291bada206c7b755a921602f27e8c5b156d19c1a2ef5745dc2582fadb4424e6",
        "reference": 3,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "BuyAtNight",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "renewPass",
        "notationRole": "usage",
        "objective": "The buyer holds a renewed pass.",
        "owner": null,
        "presentationKey": "p:347a3e495c86e53497c2bae7353ca080badf7e538f992f8a907ae0a1a058631b",
        "reference": 5,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "BuyTicket",
              "reference": 1
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 5,
        "provenance": "authored",
        "reference": 9,
        "source": 0,
        "target": {
          "reference": 2,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 8,
        "source": 2,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 10,
        "source": 3,
        "target": {
          "reference": 1,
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
