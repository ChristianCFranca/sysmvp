# META
~~~ini
description=The Doc column of a table keeps the texts that no declared column shows in the same row: a column for the doc of the elements does not show the text of an objective, and one for the objective of a case does not show that of another
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_element_table_case_doc_column.md
viewQualifiedName=Kiosks::useCases
~~~
# SOURCE
~~~sysml
package Kiosks {
    private import StandardViewDefinitions::*;
    private import Views::*;
    package Ticketing {
        requirement def Refund { doc /* The buyer gets the money back. */ }
        use case def BuyTicket {
            objective { doc /* The buyer holds a valid ticket. */ }
        }
        use case def ReturnTicket {
            objective refund : Refund;
        }
        use case def CleanScreen {
            doc /* Once a day. */
            objective { doc /* The screen can be read. */ }
        }
    }
    view useCases : GridView {
        expose Ticketing::*;
        filter @SysML::UseCaseDefinition;
        render asElementTable {
            view Description ordered :> columnView { expose SysML::Element::documentation; }
            view Refund ordered :> columnView { expose Ticketing::ReturnTicket::refund; }
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_element_table_case_doc_column.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:abce5dc3b1fcfcacf258d65610c22082ffe7e783106967ad273e9cc98b0cda80") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Views") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind use-case-def) (name "BuyTicket")) (named (kind objective-requirement) (name "objective")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer holds a valid ticket. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind use-case-def) (name "CleanScreen")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Once a day. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind use-case-def) (name "CleanScreen")) (named (kind objective-requirement) (name "objective")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The screen can be read. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind requirement-def) (name "Refund")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer gets the money back. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind objective-requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Refund")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")) (filterMetadataTest (reference "SysML::UseCaseDefinition")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Ticketing")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind rendering) (membership (kind feature) (visibility default) (role view-rendering)) (authored (membership (kind feature) (visibility default) (role view-rendering)) (relationships (subsetting (reference "asElementTable")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "SysML::Element::documentation")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Ticketing::ReturnTicket::refund")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0))
      (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "SysML::UseCaseDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Ticketing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "SysML::Element::documentation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Ticketing::ReturnTicket::refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (form view) (state unsupported) (start 18 15) (end 18 40))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::CleanScreen")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")))))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 2 19) (end 2 27)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 9 31) (end 9 37)) (probe (position 9 31))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0) (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::Refund")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 16 20) (end 16 28)) (probe (position 16 20))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 18 16) (end 18 40)) (probe (position 18 16))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0) (authored-target "SysML::UseCaseDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 19 15) (end 19 29)) (probe (position 19 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 17 15) (end 17 27)) (probe (position 17 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Ticketing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 20 40) (end 20 50)) (probe (position 20 40))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 20 60) (end 20 89)) (probe (position 20 60))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "SysML::Element::documentation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 21 35) (end 21 45)) (probe (position 21 35))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_doc_column.md") (range (start 21 55) (end 21 86)) (probe (position 21 55))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Refund")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Ticketing::ReturnTicket::refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_doc_column.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:7196e200ebc981add7da6caa9e9664739fe226fe98c18a34a2fcf2d5c7dd0750",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_element_table_case_doc_column.md",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/views.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        5,
        21,
        5,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        21,
        8,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        21,
        11,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        9,
        16,
        17
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Ticketing::BuyTicket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Ticketing::CleanScreen"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Ticketing::ReturnTicket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Description"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Refund"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Views::asElementTable"
    }
  ],
  "selectedView": {
    "reference": 3,
    "kind": "grid-view",
    "name": "useCases",
    "source": 3
  },
  "rendering": {
    "kind": "element-table",
    "status": "supported",
    "target": 6
  },
  "elementTable": {
    "columns": [
      {
        "kind": "identifier"
      },
      {
        "kind": "name"
      },
      {
        "kind": "documentation"
      },
      {
        "kind": "view",
        "reference": 4,
        "name": "Description"
      },
      {
        "kind": "view",
        "reference": 5,
        "name": "Refund"
      }
    ],
    "rows": [
      {
        "reference": 0,
        "source": 0,
        "cells": [
          null,
          "BuyTicket",
          "The buyer holds a valid ticket.",
          null,
          null
        ]
      },
      {
        "reference": 2,
        "source": 1,
        "cells": [
          null,
          "ReturnTicket",
          null,
          null,
          "The buyer gets the money back."
        ]
      },
      {
        "reference": 1,
        "source": 2,
        "cells": [
          null,
          "CleanScreen",
          null,
          "Once a day.",
          null
        ]
      }
    ]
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
      2
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [],
      "columns": [],
      "complete": false,
      "layout": "element-table",
      "rows": [
        2,
        1,
        0
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "CleanScreen",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:732f583f944a4d59fd150783cbd982934abfe188fc771eb3e6dda02a0ea07368",
        "reference": 1,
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
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "ReturnTicket",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:b5615b22baa8bb774e60de938e9f6e03eae557190ae4b9ecb011966e9b5e1e45",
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
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "BuyTicket",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:b80cfd6736774a2f085bb65a192401487c49cc57b07d168925a0a197862d0988",
        "reference": 0,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [],
    "scene": {
      "kind": "grid"
    }
  }
}

~~~
