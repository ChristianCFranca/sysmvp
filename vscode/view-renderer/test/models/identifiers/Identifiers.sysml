package Kiosk {
    package <'P-1'> Hardware { part def Printer; }
    part def <'D-1'> Machine {
        part <'M-1'> printer : Hardware::Printer;
        port <'IF-1'> slot;
        attribute <'A-1'> mass;
    }
    part <'M-0'> kiosk : Machine;
    part <'M-9'>;
    concern <'C-1'> speed;
    use case def BuyTicket { objective { frame speed; } }
    use case <'UC-1'> buyTicket : BuyTicket;
    action <'F-0'> sell {
        action <'F-1'> choose;
        action <'F-2'> pay;
        first choose then pay;
    }
    state <'S-0'> modes {
        state <'S-1'> idle;
        state <'S-2'> selling;
        transition first idle then selling;
    }

    /** Every declaration says its short name, whatever it declares. */
    view everything : StandardViewDefinitions::GeneralView {
        expose Hardware::**;
        expose Machine;
        expose kiosk;
        expose Kiosk::'M-9';
        expose BuyTicket;
        expose buyTicket;
        expose sell;
        expose modes;
    }
    view selling : StandardViewDefinitions::ActionFlowView { expose sell; }
    view modeStates : StandardViewDefinitions::StateTransitionView { expose modes; }
    view inside : StandardViewDefinitions::InterconnectionView { expose kiosk; }
    view speedTrace : StandardViewDefinitions::GeneralView {
        expose speed;
        expose buyTicket;
        render Views::asTreeDiagram { attribute showCompartments = false; }
    }
}
