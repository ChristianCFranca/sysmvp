# META
~~~ini
description=A usage of an interaction shows the events that the interaction declares, also those that no message reaches
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_events_inherited.md
viewQualifiedName=LibraryLoan::mondayView
~~~
# SOURCE
~~~sysml
package LibraryLoan {
    private import StandardViewDefinitions::*;

    part def Reader;
    part def Desk {
        event occurrence openedForTheDay;
        perform action countVisitors;
    }
    item def LoanRequest;
    item def Book;
    occurrence closingBell;

    occurrence def BorrowBook {
        doc /* A reader borrows a book. Some of what each one does crosses to nobody. */
        ref part reader : Reader {
            event occurrence bookChosen;
            then event occurrence requestMade;
            then event occurrence bookReceived;
            then event occurrence returnPlanned;
        }
        ref part desk : Desk {
            event occurrence requestTaken;
            then perform action stampBook;
            then event occurrence bookHanded;
            then event closingBell;
            first openedForTheDay then requestTaken;
        }
        message request of LoanRequest
            from reader.requestMade to desk.requestTaken;
        message book of Book
            from desk.bookHanded to reader.bookReceived;
    }
    occurrence mondayLoan : BorrowBook;

    view borrowView : SequenceView {
        expose BorrowBook;
    }
    view mondayView : SequenceView {
        expose mondayLoan;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sequence_events_inherited.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:de12312cecf2ed94f3543180f311c81442d151125bdac5b38a3a9b26e30d0c05") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A reader borrows a book. Some of what each one does crosses to nobody. "))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "desk::bookHanded")) (flowTarget (reference "reader::bookReceived")) (flowPayloadType (reference "Book")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Desk")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "closingBell")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "openedForTheDay")) (succession (reference "requestTaken")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (kind perform-action) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Reader")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "reader::requestMade")) (flowTarget (reference "desk::requestTaken")) (flowPayloadType (reference "LoanRequest")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (kind perform-action) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "BorrowBook")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell"))) (kind occurrence) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind occurrence) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BorrowBook")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "mondayLoan")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0))
      (authored-target "desk::bookHanded")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0))
      (authored-target "reader::bookReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Book")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0))
      (authored-target "Desk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "closingBell")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "openedForTheDay")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0))
      (authored-target "Reader")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0))
      (authored-target "reader::requestMade")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0))
      (authored-target "desk::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "LoanRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0))
      (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "mondayLoan")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::MessageAction")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))
      (type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))
      (type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))))
      (effective-type (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (source inherited) (from (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))))
      (effective-type (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Flow")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::Message")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::MessageAction")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::FlowTransfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::countVisitors")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::enactedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object::involvingPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan")))
      (type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 30 17) (end 30 32)) (probe (position 30 17))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0) (authored-target "desk::bookHanded")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 30 36) (end 30 55)) (probe (position 30 36))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0) (authored-target "reader::bookReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 29 24) (end 29 28)) (probe (position 29 24))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0) (authored-target "Book")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Book")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 20 24) (end 20 28)) (probe (position 20 24))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0) (authored-target "Desk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 24 23) (end 24 34)) (probe (position 24 23))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "closingBell")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::closingBell")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 25 18) (end 25 33)) (probe (position 25 18))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "openedForTheDay")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 25 39) (end 25 51)) (probe (position 25 39))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 14 26) (end 14 32)) (probe (position 14 26))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0) (authored-target "Reader")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::Reader")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 28 17) (end 28 35)) (probe (position 28 17))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0) (authored-target "reader::requestMade")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 28 39) (end 28 56)) (probe (position 28 39))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0) (authored-target "desk::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 27 27) (end 27 38)) (probe (position 27 27))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0) (authored-target "LoanRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::LoanRequest")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 34 22) (end 34 34)) (probe (position 34 22))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 35 15) (end 35 25)) (probe (position 35 15))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 32 28) (end 32 38)) (probe (position 32 28))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0) (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::BorrowBook")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 37 22) (end 37 34)) (probe (position 37 22))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_inherited.md") (range (start 38 15) (end 38 25)) (probe (position 38 15))
    (reference (id (source (node (document "memory://snapshot/sequence_events_inherited.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "mondayLoan")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_inherited.md") (qualified-name "LibraryLoan::mondayLoan")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:1d6c4aeb47634a5ca77d2f02d1a192f60e879cf897b10f719f6459c3010b900d",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_events_inherited.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        5,
        25,
        5,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        23,
        6,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        17,
        14,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        26,
        14,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        29,
        15,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        34,
        16,
        45
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        34,
        17,
        46
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        34,
        18,
        47
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        17,
        20,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        24,
        20,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        29,
        21,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        32,
        22,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        34,
        23,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        12,
        24,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        23,
        24,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        12,
        25,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        18,
        25,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        39,
        25,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        16,
        27,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        27,
        27,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        17,
        28,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        39,
        28,
        56
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        16,
        29,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        24,
        29,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        17,
        30,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        36,
        30,
        55
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        15,
        32,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        28,
        32,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        9,
        37,
        19
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::Book"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::book"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::book::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::desk"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::desk::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::desk::bookHanded"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::desk::requestTaken"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::desk::stampBook"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::reader"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::reader::bookChosen"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::reader::bookReceived"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::reader::requestMade"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::reader::returnPlanned"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::request"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::BorrowBook::request::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::Desk"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::Desk::countVisitors"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::Desk::openedForTheDay"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::LoanRequest"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::Reader"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::closingBell"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::mondayLoan"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::mondayView"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book",
      "source": 25,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book::",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book::",
      "source": 25,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "OccurrenceUsage",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::desk",
      "source": 13,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::desk",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request::",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request::",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "containment",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowPayloadType",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "flowSource",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "flowTarget",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "referenceSubsetting",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "flow",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "succession",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "succession",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "succession",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "typing",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "succession",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "succession",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "flow",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "succession",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "flowPayloadType",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 59,
      "relationshipKind": "flowSource",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 60,
      "relationshipKind": "flowTarget",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "succession",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 22
    }
  ],
  "selectedView": {
    "reference": 23,
    "kind": "sequence-view",
    "name": "mondayView",
    "source": 28
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 1,
        "provenance": "implied",
        "reference": 73,
        "source": 0,
        "target": 1
      },
      {
        "kind": "flow",
        "navigation": 23,
        "origin": 1,
        "provenance": "implied",
        "reference": 52,
        "source": 13,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 2,
        "provenance": "authored",
        "reference": 34,
        "source": 1,
        "target": 2
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 3,
        "provenance": "authored",
        "reference": 39,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 4,
        "provenance": "authored",
        "reference": 35,
        "source": 1,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 5,
        "provenance": "authored",
        "reference": 40,
        "source": 4,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 11,
        "provenance": "implied",
        "reference": 74,
        "source": 0,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 0,
        "origin": 17,
        "provenance": "implied",
        "reference": 41,
        "source": 11,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 18,
        "provenance": "implied",
        "reference": 42,
        "source": 11,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 12,
        "provenance": "authored",
        "reference": 43,
        "source": 11,
        "target": 12
      },
      {
        "kind": "succession",
        "navigation": 13,
        "origin": 12,
        "provenance": "authored",
        "reference": 53,
        "source": 13,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 15,
        "provenance": "authored",
        "reference": 44,
        "source": 11,
        "target": 15
      },
      {
        "kind": "succession",
        "navigation": 16,
        "origin": 15,
        "provenance": "implied",
        "reference": 72,
        "source": 17,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 13,
        "provenance": "authored",
        "reference": 45,
        "source": 11,
        "target": 13
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 13,
        "provenance": "authored",
        "reference": 55,
        "source": 16,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 14,
        "provenance": "authored",
        "reference": 46,
        "source": 11,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 11,
        "origin": 16,
        "provenance": "authored",
        "reference": 47,
        "source": 11,
        "target": 16
      },
      {
        "kind": "succession",
        "navigation": 11,
        "origin": 16,
        "provenance": "authored",
        "reference": 54,
        "source": 14,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 2,
        "origin": 19,
        "provenance": "implied",
        "reference": 75,
        "source": 0,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 20,
        "provenance": "authored",
        "reference": 56,
        "source": 19,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 5,
        "origin": 21,
        "provenance": "authored",
        "reference": 57,
        "source": 19,
        "target": 21
      },
      {
        "kind": "succession",
        "navigation": 5,
        "origin": 21,
        "provenance": "authored",
        "reference": 61,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 22,
        "provenance": "authored",
        "reference": 58,
        "source": 19,
        "target": 22
      },
      {
        "kind": "succession",
        "navigation": 6,
        "origin": 22,
        "provenance": "authored",
        "reference": 64,
        "source": 21,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 23,
        "provenance": "authored",
        "reference": 59,
        "source": 19,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 7,
        "origin": 23,
        "provenance": "authored",
        "reference": 62,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 6,
        "provenance": "implied",
        "reference": 76,
        "source": 0,
        "target": 6
      },
      {
        "kind": "flow",
        "navigation": 19,
        "origin": 6,
        "provenance": "implied",
        "reference": 63,
        "source": 21,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 7,
        "provenance": "authored",
        "reference": 65,
        "source": 6,
        "target": 7
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 8,
        "provenance": "authored",
        "reference": 70,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 9,
        "provenance": "authored",
        "reference": 66,
        "source": 6,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 10,
        "provenance": "authored",
        "reference": 71,
        "source": 9,
        "target": 10
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        6,
        1
      ],
      "participants": [
        19,
        11
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              19,
              11
            ],
            "provenance": "inherited"
          },
          {
            "kind": "connections",
            "members": [
              6,
              1
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "mondayLoan",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:c1a736d8fddd96a8fa9a5bd8947c5dc21eec449c2726404911b2135e9f910286",
        "reference": 22,
        "source": 26,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "BorrowBook",
              "reference": 1
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              2,
              4
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "book",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:a5086a09d6789b970652231312c22152fe20b5727c24f28e0ee425c453686081",
        "reference": 2,
        "source": 22,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              3
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 1,
        "presentationKey": "p:86b79f91033dc8e2364aff19ea15d825c09b733d242c7fc3e9d0efb7a1edec3b",
        "reference": 24,
        "source": 24,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 2,
        "presentationKey": "p:a4c3a8ca103284883b8db50fd02e5c5e7d4ad902c3baa71ab75780022d9226aa",
        "reference": 26,
        "source": 24,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              5
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 1,
        "presentationKey": "p:b45ec539ddc37ad9f53d9ecdb47ce6d7e37208c54c941aa25e36c013ca974863",
        "reference": 25,
        "source": 25,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 4,
        "presentationKey": "p:13b099afaa19b75494c7695b83619c8e64527935ffbc0dcf9dee7e4a57fa086f",
        "reference": 27,
        "source": 25,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              7,
              9
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowUsage",
        "multiplicity": null,
        "name": "request",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:f86ea4ddd2cd733817cf277e8cb38ef7577ae6f539a6cd8a37dcb953256d741e",
        "reference": 14,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              8
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 6,
        "presentationKey": "p:c98358b2ba8226f93d61e96ca50cf8d1a76830045d410cff7493f8834a2dae61",
        "reference": 30,
        "source": 20,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 7,
        "presentationKey": "p:c5e7846945b8b786affa38ae8a40a173e171d2aaceff2bd8b95647ed18cc2b7e",
        "reference": 32,
        "source": 20,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "members",
            "members": [
              10
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "FlowEnd",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 6,
        "presentationKey": "p:0de87f7eec92ca69ae224ebbe6e3e4a2898a8876370a27492b005a7a0115f5d6",
        "reference": 31,
        "source": 21,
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
        "metaclass": "Feature",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 9,
        "presentationKey": "p:7d61f9f3dad41e98f46c0f3eb51575468e7fb25de24ca00f0693640f4cad6aec",
        "reference": 33,
        "source": 21,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              16
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              18
            ],
            "provenance": "inherited"
          },
          {
            "kind": "occurrences",
            "members": [
              14,
              13,
              12
            ],
            "provenance": "direct"
          },
          {
            "kind": "occurrences",
            "members": [
              17
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "desk",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:208579518f5845aa3c9223c38bc29fd5ecf9652ede1048c352fa83388a795837",
        "reference": 4,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Desk",
              "reference": 16
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:c9c67d6f8c4779e387e2146eee2f9ce949ab2e085736ba745c73ae4531623aaf",
        "reference": 28,
        "source": 13,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "bookHanded",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:265e8c0e9fbc39d40dafd1d456e8bea614e77976ce81dbb9ad9c416c99116b62",
        "reference": 6,
        "source": 12,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "requestTaken",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:c904c8a580e674f4445a59bb62ba5c025091528033d18885d16a9db4b3f78bc7",
        "reference": 7,
        "source": 10,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 11,
        "presentationKey": "p:76e0fbe3146a3ba9fd2c22d1dd7dc366cb2aff7cebce2cb51bae19ed5aba0a4c",
        "reference": 29,
        "source": 15,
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
        "metaclass": "PerformActionUsage",
        "multiplicity": null,
        "name": "stampBook",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:780cf8056dfe53fbc9767a1a795ad91c92e1dc9ebeaf90c60190e8a0fff502b8",
        "reference": 8,
        "source": 11,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "openedForTheDay",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:207f4f2da490facfefca5bcb0241d90f27d43ae1aadf37a05cc9a88bba83e3ca",
        "reference": 18,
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
        "metaclass": "PerformActionUsage",
        "multiplicity": null,
        "name": "countVisitors",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:5ff6b9abfe858486db16c06bbe331828d285fbcb4eabe5ffefbeccf22657b675",
        "reference": 17,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "occurrences",
            "members": [
              20,
              21,
              22,
              23
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "reader",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:3179712ca18700a520b28dd2ad439267d57da4bd274b53474dbe965ead20da34",
        "reference": 9,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Reader",
              "reference": 20
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "bookChosen",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:8f9a84f20d2f3aa468ce03c6023fe39f526400197468ec870f898a3ce09a47c7",
        "reference": 10,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "requestMade",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:30e63d984ff74f4488514321fb0af0588bab14ecf9f3ac8ceb611e30e37374f2",
        "reference": 12,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "bookReceived",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:69d974e9ceb97893419fff9cdd49608988a66e28cc9a5f494c251c73b9cffaf3",
        "reference": 11,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "returnPlanned",
        "notationRole": "usage",
        "owner": 19,
        "presentationKey": "p:744e457687baa7e338177ff6b0dc0ef47fc51e8b2011bbb55247620d4829cc31",
        "reference": 13,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 27,
        "provenance": "authored",
        "reference": 77,
        "source": 0,
        "target": {
          "reference": 1,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 23,
        "provenance": "authored",
        "reference": 36,
        "source": 1,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 24,
        "provenance": "authored",
        "reference": 37,
        "source": 1,
        "target": {
          "node": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 25,
        "provenance": "authored",
        "reference": 38,
        "source": 1,
        "target": {
          "node": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 48,
        "source": 11,
        "target": {
          "reference": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 14,
        "provenance": "authored",
        "reference": 49,
        "source": 12,
        "target": {
          "reference": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 16,
        "provenance": "authored",
        "reference": 50,
        "source": 15,
        "target": {
          "node": 17,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 17,
        "provenance": "authored",
        "reference": 51,
        "source": 15,
        "target": {
          "node": 14,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 60,
        "source": 19,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 19,
        "provenance": "authored",
        "reference": 67,
        "source": 6,
        "target": {
          "reference": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 20,
        "provenance": "authored",
        "reference": 68,
        "source": 6,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 21,
        "provenance": "authored",
        "reference": 69,
        "source": 6,
        "target": {
          "node": 14,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "contradictions": [],
      "events": [
        {
          "lifeline": 0,
          "node": 21
        },
        {
          "lifeline": 1,
          "node": 14
        },
        {
          "lifeline": 1,
          "node": 13
        },
        {
          "lifeline": 0,
          "node": 22
        },
        {
          "lifeline": 1,
          "node": 17
        },
        {
          "lifeline": 0,
          "node": 20
        },
        {
          "lifeline": 0,
          "node": 23
        },
        {
          "lifeline": 1,
          "node": 16
        },
        {
          "lifeline": 1,
          "node": 12
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 19,
          "owner": null
        },
        {
          "head": "part",
          "node": 11,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "request",
          "navigation": 18,
          "node": 6,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 0,
            "status": "resolved"
          },
          "target": {
            "event": 1,
            "status": "resolved"
          }
        },
        {
          "label": "book",
          "navigation": 22,
          "node": 1,
          "phase": null,
          "provenance": "authored",
          "source": {
            "event": 2,
            "status": "resolved"
          },
          "target": {
            "event": 3,
            "status": "resolved"
          }
        }
      ],
      "phases": [],
      "rows": [
        {
          "events": [
            4
          ],
          "phase": null,
          "unorderedWith": []
        },
        {
          "events": [
            5
          ],
          "phase": null,
          "unorderedWith": [
            0
          ]
        },
        {
          "events": [
            0,
            1
          ],
          "phase": null,
          "unorderedWith": []
        },
        {
          "events": [
            7
          ],
          "phase": null,
          "unorderedWith": []
        },
        {
          "events": [
            2,
            3
          ],
          "phase": null,
          "unorderedWith": []
        },
        {
          "events": [
            6
          ],
          "phase": null,
          "unorderedWith": []
        },
        {
          "events": [
            8
          ],
          "phase": null,
          "unorderedWith": [
            5
          ]
        }
      ],
      "stretches": [
        {
          "first": 0,
          "last": 1,
          "unordered": true
        },
        {
          "first": 5,
          "last": 6,
          "unordered": true
        }
      ],
      "successions": [
        {
          "navigation": 5,
          "source": 5,
          "target": 0
        },
        {
          "navigation": 6,
          "source": 0,
          "target": 3
        },
        {
          "navigation": 7,
          "source": 3,
          "target": 6
        },
        {
          "navigation": 11,
          "source": 1,
          "target": 7
        },
        {
          "navigation": 12,
          "source": 7,
          "target": 2
        },
        {
          "navigation": 13,
          "source": 2,
          "target": 8
        },
        {
          "navigation": 16,
          "source": 4,
          "target": 1
        }
      ]
    }
  }
}

~~~
