# META
~~~ini
description=The columns of a table of use cases show the subject, every actor and the text of the objective, inherited ones included; what a case has only from the library is an empty cell, and a filter does not select it
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_element_table_case_columns.md
viewQualifiedName=Kiosks::useCases
~~~
# SOURCE
~~~sysml
package Kiosks {
    private import StandardViewDefinitions::*;
    private import Views::*;
    package Ticketing {
        part def Kiosk;
        part def Person;
        requirement def Refund { doc /* The buyer gets the money back. */ }
        use case def BuyTicket {
            subject kiosk : Kiosk;
            actor buyer : Person;
            actor companion : Person;
            objective { doc /* The buyer holds a valid ticket. */ }
        }
        use case buyAtNight : BuyTicket;
        use case def ReturnTicket {
            doc /* Only for unused tickets. */
            subject kiosk : Kiosk;
            actor buyer : Person;
            objective refund : Refund;
        }
        use case def CleanScreen {
            subject kiosk : Kiosk;
            objective;
        }
        use case def Restart;
    }
    view useCases : GridView {
        expose Ticketing::*;
        filter @SysML::UseCaseDefinition or @SysML::UseCaseUsage;
        render asElementTable {
            view Subject ordered :> columnView { expose Cases::Case::subj; }
            view Actors ordered :> columnView { expose Cases::Case::actors; }
            view Objective ordered :> columnView { expose Cases::Case::obj; }
            view Parts ordered :> columnView { filter @SysML::PartUsage; }
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_element_table_case_columns.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:24a64ac15bf720d38a8c2c590270b188210f746b1623a02c18e43841e63867b1") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Views") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (kind case-actor) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (kind case-actor) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Kiosk")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind use-case-def) (name "BuyTicket")) (named (kind objective-requirement) (name "objective")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer holds a valid ticket. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Kiosk")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (kind objective-requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind requirement-def) (name "Refund")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The buyer gets the money back. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Restart"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Ticketing")) (named (kind use-case-def) (name "ReturnTicket")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "Only for unused tickets. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (kind case-actor) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Person")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (kind subject) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Kiosk")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind objective-requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Refund")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (kind use-case) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BuyTicket")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")) (filterMetadataTest (reference "SysML::UseCaseDefinition")) (filterMetadataTest (reference "SysML::UseCaseUsage")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Ticketing")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind rendering) (membership (kind feature) (visibility default) (role view-rendering)) (authored (membership (kind feature) (visibility default) (role view-rendering)) (relationships (subsetting (reference "asElementTable")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Cases::Case::actors")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Cases::Case::obj")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")) (filterMetadataTest (reference "SysML::PartUsage")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Cases::Case::subj")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (kind featureTyping) (ordinal 0))
      (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (kind featureTyping) (ordinal 0))
      (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (kind featureTyping) (ordinal 0))
      (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (kind featureTyping) (ordinal 0))
      (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0))
      (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (kind featureTyping) (ordinal 0))
      (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "SysML::UseCaseDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 1))
      (authored-target "SysML::UseCaseUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseUsage")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Ticketing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Cases::Case::actors")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Cases::Case::obj")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "SysML::PartUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::PartUsage")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Cases::Case::subj")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 1)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::PartUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Restart"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::obj"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (form view) (state unsupported) (start 28 15) (end 28 64))
    (filter (owner (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (form view) (state unsupported) (start 33 54) (end 33 71))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::objective")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::objective")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Restart")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subj")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight")))
      (type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")))))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 2 19) (end 2 27)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 9 26) (end 9 32)) (probe (position 9 26))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::buyer"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 10 30) (end 10 36)) (probe (position 10 30))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::companion"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 8 28) (end 8 33)) (probe (position 8 28))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket::kiosk"))) (kind featureTyping) (ordinal 0) (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 21 28) (end 21 33)) (probe (position 21 28))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::CleanScreen::kiosk"))) (kind featureTyping) (ordinal 0) (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 17 26) (end 17 32)) (probe (position 17 26))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::buyer"))) (kind featureTyping) (ordinal 0) (authored-target "Person")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Person")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 16 28) (end 16 33)) (probe (position 16 28))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::kiosk"))) (kind featureTyping) (ordinal 0) (authored-target "Kiosk")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Kiosk")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 18 31) (end 18 37)) (probe (position 18 31))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::ReturnTicket::refund"))) (kind featureTyping) (ordinal 0) (authored-target "Refund")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::Refund")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 13 30) (end 13 39)) (probe (position 13 30))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::buyAtNight"))) (kind featureTyping) (ordinal 0) (authored-target "BuyTicket")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing::BuyTicket")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 26 20) (end 26 28)) (probe (position 26 20))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 28 16) (end 28 40)) (probe (position 28 16))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 0) (authored-target "SysML::UseCaseDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseDefinition")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 28 45) (end 28 64)) (probe (position 28 45))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::useCases"))) (kind filterMetadataTest) (ordinal 1) (authored-target "SysML::UseCaseUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::UseCaseUsage")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 29 15) (end 29 29)) (probe (position 29 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 27 15) (end 27 27)) (probe (position 27 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Ticketing")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_case_columns.md") (qualified-name "Kiosks::Ticketing")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 31 35) (end 31 45)) (probe (position 31 35))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 31 55) (end 31 74)) (probe (position 31 55))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Actors")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Cases::Case::actors")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::actors")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 32 38) (end 32 48)) (probe (position 32 38))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 32 58) (end 32 74)) (probe (position 32 58))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Objective")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Cases::Case::obj")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::obj")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 33 34) (end 33 44)) (probe (position 33 34))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 33 55) (end 33 71)) (probe (position 33 55))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Parts"))))) (kind filterMetadataTest) (ordinal 0) (authored-target "SysML::PartUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::PartUsage")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 30 36) (end 30 46)) (probe (position 30 36))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_case_columns.md") (range (start 30 56) (end 30 73)) (probe (position 30 56))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_case_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "useCases")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Subject")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Cases::Case::subj")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subj")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:cb699a53decd24e9cd9366e4f360ac7cd01201440be8b996b5df0875a03a23ec",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_element_table_case_columns.md",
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
        7,
        21,
        7,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        17,
        13,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        30,
        13,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        21,
        14,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        21,
        20,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        21,
        24,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        9,
        26,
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
      "qualifiedName": "Kiosks::Ticketing::Restart"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Ticketing::ReturnTicket"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Ticketing::buyAtNight"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Actors"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Objective"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Parts"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::useCases::::Subject"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Views::asElementTable"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 4
    }
  ],
  "selectedView": {
    "reference": 5,
    "kind": "grid-view",
    "name": "useCases",
    "source": 6
  },
  "rendering": {
    "kind": "element-table",
    "status": "supported",
    "target": 10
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
        "reference": 9,
        "name": "Subject"
      },
      {
        "kind": "view",
        "reference": 6,
        "name": "Actors"
      },
      {
        "kind": "view",
        "reference": 7,
        "name": "Objective"
      },
      {
        "kind": "view",
        "reference": 8,
        "name": "Parts"
      }
    ],
    "rows": [
      {
        "reference": 0,
        "source": 0,
        "cells": [
          null,
          "BuyTicket",
          null,
          "kiosk",
          "buyer, companion",
          "The buyer holds a valid ticket.",
          "buyer, companion"
        ]
      },
      {
        "reference": 4,
        "source": 1,
        "cells": [
          null,
          "buyAtNight",
          null,
          "kiosk",
          "buyer, companion",
          "The buyer holds a valid ticket.",
          "buyer, companion"
        ]
      },
      {
        "reference": 3,
        "source": 3,
        "cells": [
          null,
          "ReturnTicket",
          "Only for unused tickets.",
          "kiosk",
          "buyer",
          "The buyer gets the money back.",
          "buyer"
        ]
      },
      {
        "reference": 1,
        "source": 4,
        "cells": [
          null,
          "CleanScreen",
          null,
          "kiosk",
          null,
          null,
          null
        ]
      },
      {
        "reference": 2,
        "source": 5,
        "cells": [
          null,
          "Restart",
          null,
          null,
          null,
          null,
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
    "edges": [
      {
        "kind": "typing",
        "navigation": 2,
        "origin": 4,
        "provenance": "authored",
        "reference": 11,
        "source": 4,
        "target": 3
      }
    ],
    "exposedRoots": [
      0,
      1,
      2,
      3,
      4
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [],
      "columns": [],
      "complete": false,
      "layout": "element-table",
      "rows": [
        3,
        1,
        0,
        2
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
        "presentationKey": "p:70c8ec69d76fc77babee3be3abb81d8169a32dd645f65c13f4cedf11e6476ab4",
        "reference": 1,
        "source": 4,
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
        "presentationKey": "p:0b3a9756b296e92471eebfac275355ef903c0c0bb7411230eadf9489d80073a3",
        "reference": 3,
        "source": 3,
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
        "name": "Restart",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:0e66c884ae2420057a3b646635262af539dbb4472401d4e60506109a685f29c2",
        "reference": 2,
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
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "BuyTicket",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:df73026e973e51fb9736321aaf722773e613f0bb1d2e0be471010739967fb536",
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "buyAtNight",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:676a3ac863a6b5c5eeabf2a0f51e41d854534d5ef365446ac5eb02f02124c14a",
        "reference": 4,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "BuyTicket",
              "reference": 0
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 2,
        "provenance": "authored",
        "reference": 11,
        "source": 4,
        "target": {
          "node": 3,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "grid"
    }
  }
}

~~~
