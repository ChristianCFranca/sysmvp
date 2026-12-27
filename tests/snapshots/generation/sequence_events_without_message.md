# META
~~~ini
description=Events and a performed action that no message reaches, before, between and after two messages; of what the desk has from its definition, only what the interaction orders
type=generate
libraries=standard
plugin=native:diagram
viewKind=sequence-view
viewDocument=sequence_events_without_message.md
viewQualifiedName=LibraryLoan::borrowView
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
  (document "memory://snapshot/sequence_events_without_message.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:d08142f4168e1db3e82f9096ebcb71911177862f25ebdf64e195af0492567390") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A reader borrows a book. Some of what each one does crosses to nobody. "))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "desk::bookHanded")) (flowTarget (reference "reader::bookReceived")) (flowPayloadType (reference "Book")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Desk")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "closingBell")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "openedForTheDay")) (succession (reference "requestTaken")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (kind perform-action) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Reader")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flow) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (flowSource (reference "reader::requestMade")) (flowTarget (reference "desk::requestTaken")) (flowPayloadType (reference "LoanRequest")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 0)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (kind flow-end) (membership (kind feature) (visibility default)) (facts (positional-end 1)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (kind perform-action) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "BorrowBook")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell"))) (kind occurrence) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind occurrence) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "BorrowBook")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SequenceView")))))
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "mondayLoan")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0))
      (authored-target "desk::bookHanded")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0))
      (authored-target "reader::bookReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "Book")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0))
      (authored-target "Desk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "closingBell")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "openedForTheDay")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1))
      (authored-target "requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0))
      (authored-target "Reader")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0))
      (authored-target "reader::requestMade")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0))
      (authored-target "desk::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0))
      (authored-target "LoanRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0))
      (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0))
      (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "mondayLoan")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan")))))
  )
  (relationships
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind flowSource) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0)))
    (relationship (kind flowTarget) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0)))
    (relationship (kind flowPayloadType) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::flows"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/flows.md") (qualified-name "Flows::messages"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::flowTransfers"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::transfers"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1))))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::countVisitors"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::performedActions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest"))) (target (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "book")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))
      (type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::stampBook")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))
      (type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookChosen")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::returnPlanned")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request")))
      (positional-ends (authored 2) (effective 2))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::source::sourceOutput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind flow) (name "request")) (anonymous (kind flow-end) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/transfers.md") (qualified-name "Transfers::Transfer::target::targetInput")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::countVisitors")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView")))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (subtype (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan")))
      (type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView")))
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
    (declaration (id (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView")))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 30 17) (end 30 32)) (probe (position 30 17))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowSource) (ordinal 0) (authored-target "desk::bookHanded")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::bookHanded")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 30 36) (end 30 55)) (probe (position 30 36))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowTarget) (ordinal 0) (authored-target "reader::bookReceived")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::bookReceived")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 29 24) (end 29 28)) (probe (position 29 24))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::book"))) (kind flowPayloadType) (ordinal 0) (authored-target "Book")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Book")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 20 24) (end 20 28)) (probe (position 20 24))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk"))) (kind featureTyping) (ordinal 0) (authored-target "Desk")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 24 23) (end 24 34)) (probe (position 24 23))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind occurrence) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "closingBell")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::closingBell")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 25 18) (end 25 33)) (probe (position 25 18))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "openedForTheDay")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Desk::openedForTheDay")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 25 39) (end 25 51)) (probe (position 25 39))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind occurrence-def) (name "BorrowBook")) (named (kind part) (name "desk")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 1) (authored-target "requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 14 26) (end 14 32)) (probe (position 14 26))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader"))) (kind featureTyping) (ordinal 0) (authored-target "Reader")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::Reader")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 28 17) (end 28 35)) (probe (position 28 17))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowSource) (ordinal 0) (authored-target "reader::requestMade")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::reader::requestMade")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 28 39) (end 28 56)) (probe (position 28 39))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowTarget) (ordinal 0) (authored-target "desk::requestTaken")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::desk::requestTaken")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 27 27) (end 27 38)) (probe (position 27 27))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook::request"))) (kind flowPayloadType) (ordinal 0) (authored-target "LoanRequest")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::LoanRequest")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 34 22) (end 34 34)) (probe (position 34 22))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::borrowView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 35 15) (end 35 25)) (probe (position 35 15))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "borrowView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 32 28) (end 32 38)) (probe (position 32 28))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan"))) (kind featureTyping) (ordinal 0) (authored-target "BorrowBook")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::BorrowBook")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 37 22) (end 37 34)) (probe (position 37 22))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayView"))) (kind featureTyping) (ordinal 0) (authored-target "SequenceView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::SequenceView")))))
    )
  )
  (query (document "memory://snapshot/sequence_events_without_message.md") (range (start 38 15) (end 38 25)) (probe (position 38 15))
    (reference (id (source (node (document "memory://snapshot/sequence_events_without_message.md") (path (named (kind package) (name "LibraryLoan")) (named (kind view) (name "mondayView")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "mondayLoan")
      (outcome (status resolved) (target (node (document "memory://snapshot/sequence_events_without_message.md") (qualified-name "LibraryLoan::mondayLoan")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:222d5962e00b8bd38cf8771b8745aaddd8d53e5d5b757bf4a6e1420bdcb4739b",
  "documents": [
    {
      "uri": "memory://snapshot/sequence_events_without_message.md",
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
        12,
        19,
        12,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        8,
        13,
        88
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
        34,
        9,
        34,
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
      "qualifiedName": "LibraryLoan::borrowView"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "LibraryLoan::closingBell"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Documentation",
      "ownerQualifiedName": "LibraryLoan::BorrowBook",
      "source": 3,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book",
      "source": 26,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book",
      "source": 27,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book::",
      "source": 26,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::book::",
      "source": 27,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "OccurrenceUsage",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::desk",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::desk",
      "source": 17,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request",
      "source": 22,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "FlowEnd",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request::",
      "source": 22,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Feature",
      "ownerQualifiedName": "LibraryLoan::BorrowBook::request::",
      "source": 23,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "containment",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 1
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
      "ordinal": 1,
      "relationshipKind": "flowPayloadType",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "flowSource",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 3,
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
      "ordinal": 18,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "referenceSubsetting",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "succession",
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
      "ordinal": 43,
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
      "ordinal": 57,
      "relationshipKind": "flowPayloadType",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "flowSource",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 59,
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
    }
  ],
  "selectedView": {
    "reference": 21,
    "kind": "sequence-view",
    "name": "borrowView",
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
        "navigation": 24,
        "origin": 2,
        "provenance": "authored",
        "reference": 34,
        "source": 0,
        "target": 2
      },
      {
        "kind": "flow",
        "navigation": 25,
        "origin": 2,
        "provenance": "implied",
        "reference": 57,
        "source": 14,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 3,
        "provenance": "authored",
        "reference": 39,
        "source": 2,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 4,
        "provenance": "authored",
        "reference": 44,
        "source": 3,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 5,
        "provenance": "authored",
        "reference": 40,
        "source": 2,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 6,
        "provenance": "authored",
        "reference": 45,
        "source": 5,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 12,
        "provenance": "authored",
        "reference": 35,
        "source": 0,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 0,
        "origin": 18,
        "provenance": "implied",
        "reference": 46,
        "source": 12,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 19,
        "provenance": "implied",
        "reference": 47,
        "source": 12,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 13,
        "provenance": "authored",
        "reference": 48,
        "source": 12,
        "target": 13
      },
      {
        "kind": "succession",
        "navigation": 15,
        "origin": 13,
        "provenance": "authored",
        "reference": 58,
        "source": 14,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 16,
        "provenance": "authored",
        "reference": 49,
        "source": 12,
        "target": 16
      },
      {
        "kind": "succession",
        "navigation": 18,
        "origin": 16,
        "provenance": "implied",
        "reference": 77,
        "source": 18,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 14,
        "provenance": "authored",
        "reference": 50,
        "source": 12,
        "target": 14
      },
      {
        "kind": "succession",
        "navigation": 14,
        "origin": 14,
        "provenance": "authored",
        "reference": 60,
        "source": 17,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 15,
        "provenance": "authored",
        "reference": 51,
        "source": 12,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 17,
        "provenance": "authored",
        "reference": 52,
        "source": 12,
        "target": 17
      },
      {
        "kind": "succession",
        "navigation": 13,
        "origin": 17,
        "provenance": "authored",
        "reference": 59,
        "source": 15,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 20,
        "provenance": "authored",
        "reference": 36,
        "source": 0,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 21,
        "provenance": "authored",
        "reference": 61,
        "source": 20,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 22,
        "provenance": "authored",
        "reference": 62,
        "source": 20,
        "target": 22
      },
      {
        "kind": "succession",
        "navigation": 7,
        "origin": 22,
        "provenance": "authored",
        "reference": 66,
        "source": 21,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 8,
        "origin": 23,
        "provenance": "authored",
        "reference": 63,
        "source": 20,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 8,
        "origin": 23,
        "provenance": "authored",
        "reference": 69,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 24,
        "provenance": "authored",
        "reference": 64,
        "source": 20,
        "target": 24
      },
      {
        "kind": "succession",
        "navigation": 9,
        "origin": 24,
        "provenance": "authored",
        "reference": 67,
        "source": 23,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 20,
        "origin": 7,
        "provenance": "authored",
        "reference": 37,
        "source": 0,
        "target": 7
      },
      {
        "kind": "flow",
        "navigation": 21,
        "origin": 7,
        "provenance": "implied",
        "reference": 68,
        "source": 22,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 8,
        "provenance": "authored",
        "reference": 70,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 22,
        "origin": 9,
        "provenance": "authored",
        "reference": 75,
        "source": 8,
        "target": 9
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 10,
        "provenance": "authored",
        "reference": 71,
        "source": 7,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 11,
        "provenance": "authored",
        "reference": 76,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 1,
        "provenance": "authored",
        "reference": 38,
        "source": 0,
        "target": 1
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "sequence-view",
    "metadata": {
      "messages": [
        7,
        2
      ],
      "participants": [
        20,
        12
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              20,
              12
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              7,
              2
            ],
            "provenance": "direct"
          },
          {
            "kind": "members",
            "members": [
              1
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "OccurrenceDefinition",
        "multiplicity": null,
        "name": "BorrowBook",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:91c5233d90c24d803cb17776dd0f26413d9e7416288e80daa8f883f2990bc2de",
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
        "metaclass": "Documentation",
        "multiplicity": null,
        "name": null,
        "notationRole": "annotation",
        "owner": 0,
        "presentationKey": "p:be95e15466603af7b452feeea99cd187e7b4045f104a9bd21c1d88b96b19b42a",
        "reference": 23,
        "source": 3,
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
              3,
              5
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
        "presentationKey": "p:b2eccb4d6a329de2a399ccc99a5ce1a61e8a52dbfc6cb90f0d9d64bbb9ca8a8a",
        "reference": 2,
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
              4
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
        "owner": 2,
        "presentationKey": "p:65eda4fd7252550eae05245569aaefa61e9e5ce4f60112dd365bafd87d74ee8c",
        "reference": 24,
        "source": 26,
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
        "owner": 3,
        "presentationKey": "p:cd6b39f35a5c0d30f55abfb9c1513a17dde25af936e04465fd531b59b1f3c898",
        "reference": 26,
        "source": 26,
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
              6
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
        "owner": 2,
        "presentationKey": "p:43874190cb3b0d0575fd55e8e7ffe3b7f097b9b93e4c443632375eaba2d93d8f",
        "reference": 25,
        "source": 27,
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
        "owner": 5,
        "presentationKey": "p:084ef7db2d09f0b420fac88eba951a45def56e68f0d446a58423d08b84c0479f",
        "reference": 27,
        "source": 27,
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
              8,
              10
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
        "presentationKey": "p:b6e564f8cf9ef526045edc5692626065a29bd9e91ff9bb752ebb8058044773cb",
        "reference": 14,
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
              9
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
        "owner": 7,
        "presentationKey": "p:be759942e5e74025e2a3fbd61560d77d7fbec04e59a395be4f12a1709991ca1d",
        "reference": 30,
        "source": 22,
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
        "owner": 8,
        "presentationKey": "p:80bb218eb984d8836dc4ce2a9b8abdfd2a7933afef0deabfb4e291170c01f522",
        "reference": 32,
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
              11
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
        "owner": 7,
        "presentationKey": "p:fc7aaf8f92e2317f124d128c7d21d0f588502864a89c748c6265127c72ee1d0a",
        "reference": 31,
        "source": 23,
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
        "owner": 10,
        "presentationKey": "p:0ad8a8b89e7fae634c6b086f2ef52fdbe41b64b048320e628dc48d4de3487bd4",
        "reference": 33,
        "source": 23,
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
              17
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              19
            ],
            "provenance": "inherited"
          },
          {
            "kind": "occurrences",
            "members": [
              15,
              14,
              13
            ],
            "provenance": "direct"
          },
          {
            "kind": "occurrences",
            "members": [
              18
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
        "presentationKey": "p:e0d6fbd0a87fef4764b952bc8c40cf76bae26aca6cec37a9dcbe1b4e40ee82c5",
        "reference": 4,
        "source": 10,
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
        "owner": 12,
        "presentationKey": "p:458dafaf2305dd2fb9cb22119f3de3cbb535f9463d8c27131c8c3c4142089dec",
        "reference": 28,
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
        "metaclass": "OccurrenceUsage",
        "multiplicity": null,
        "name": "bookHanded",
        "notationRole": "usage",
        "owner": 12,
        "presentationKey": "p:acc70b56b5a9b8eee3a67a04ea5df1917c005256aee9dbdf3e1e014c7b093453",
        "reference": 6,
        "source": 14,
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
        "owner": 12,
        "presentationKey": "p:94024b9af6be0de2446a0783322f98596db583eb076270fe4fdef353b4422afb",
        "reference": 7,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 12,
        "presentationKey": "p:049933011cc8b2a30f73cb74d4fdec304950c066d2773bc5508e3a4bc07f972f",
        "reference": 29,
        "source": 17,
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
        "owner": 12,
        "presentationKey": "p:2c991536935a4d0e0e99992fc2bb28b28c55a791295cd0bcffda36263ed576c5",
        "reference": 8,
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
        "name": "openedForTheDay",
        "notationRole": "usage",
        "owner": 12,
        "presentationKey": "p:94143c3e5c99323de5a1a9ea1180a5f0d50592b8f7ea46e23290cbebbd9b973b",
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
        "owner": 12,
        "presentationKey": "p:23037141ad133a44ed2759e1cdba2b2fcc5843606a240d8722775e672533a29f",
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
              21,
              22,
              23,
              24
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
        "presentationKey": "p:d273e6f1c0676f497779eaa5859b251312d328eb1cbf138784cd5b8d9c2db7cd",
        "reference": 9,
        "source": 4,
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
        "owner": 20,
        "presentationKey": "p:1b259b3fa3e075827c8b7f5c9e60a80cc4f17b872acdd6da28fbcbe5e09d6060",
        "reference": 10,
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
        "name": "requestMade",
        "notationRole": "usage",
        "owner": 20,
        "presentationKey": "p:a03d3be900243270b2779f9bb1cb8da9ecfc3de0350f694d7e45e1d25f400268",
        "reference": 12,
        "source": 7,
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
        "owner": 20,
        "presentationKey": "p:31dc0f8f02951c215e2a61434241ecf3c1710c47fa6d96992e08b04187204249",
        "reference": 11,
        "source": 8,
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
        "owner": 20,
        "presentationKey": "p:83b081ba05f7b97f097d3a7507aaf5bd5ed454bbb1981a2f97e90a01d5b3aa41",
        "reference": 13,
        "source": 9,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "flowPayloadType",
        "navigation": 25,
        "provenance": "authored",
        "reference": 41,
        "source": 2,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 26,
        "provenance": "authored",
        "reference": 42,
        "source": 2,
        "target": {
          "node": 14,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 27,
        "provenance": "authored",
        "reference": 43,
        "source": 2,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 11,
        "provenance": "authored",
        "reference": 53,
        "source": 12,
        "target": {
          "reference": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 16,
        "provenance": "authored",
        "reference": 54,
        "source": 13,
        "target": {
          "reference": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 18,
        "provenance": "authored",
        "reference": 55,
        "source": 16,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 19,
        "provenance": "authored",
        "reference": 56,
        "source": 16,
        "target": {
          "node": 15,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 5,
        "provenance": "authored",
        "reference": 65,
        "source": 20,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "flowPayloadType",
        "navigation": 21,
        "provenance": "authored",
        "reference": 72,
        "source": 7,
        "target": {
          "reference": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "flowSource",
        "navigation": 22,
        "provenance": "authored",
        "reference": 73,
        "source": 7,
        "target": {
          "node": 22,
          "status": "resolved"
        }
      },
      {
        "kind": "flowTarget",
        "navigation": 23,
        "provenance": "authored",
        "reference": 74,
        "source": 7,
        "target": {
          "node": 15,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "contradictions": [],
      "events": [
        {
          "lifeline": 0,
          "node": 22
        },
        {
          "lifeline": 1,
          "node": 15
        },
        {
          "lifeline": 1,
          "node": 14
        },
        {
          "lifeline": 0,
          "node": 23
        },
        {
          "lifeline": 1,
          "node": 18
        },
        {
          "lifeline": 0,
          "node": 21
        },
        {
          "lifeline": 0,
          "node": 24
        },
        {
          "lifeline": 1,
          "node": 17
        },
        {
          "lifeline": 1,
          "node": 13
        }
      ],
      "kind": "sequence",
      "lifelines": [
        {
          "head": "part",
          "node": 20,
          "owner": null
        },
        {
          "head": "part",
          "node": 12,
          "owner": null
        }
      ],
      "messages": [
        {
          "label": "request",
          "navigation": 20,
          "node": 7,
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
          "navigation": 24,
          "node": 2,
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
          "navigation": 7,
          "source": 5,
          "target": 0
        },
        {
          "navigation": 8,
          "source": 0,
          "target": 3
        },
        {
          "navigation": 9,
          "source": 3,
          "target": 6
        },
        {
          "navigation": 13,
          "source": 1,
          "target": 7
        },
        {
          "navigation": 14,
          "source": 7,
          "target": 2
        },
        {
          "navigation": 15,
          "source": 2,
          "target": 8
        },
        {
          "navigation": 18,
          "source": 4,
          "target": 1
        }
      ]
    }
  }
}

~~~
