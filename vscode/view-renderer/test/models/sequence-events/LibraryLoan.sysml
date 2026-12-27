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
