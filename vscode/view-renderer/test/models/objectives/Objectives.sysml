package Kiosk {
    private import StandardViewDefinitions::GeneralView;

    part def Machine;
    part def Traveller;

    concern quickPurchase {
        doc /* Travellers worry about missing the train while they buy a ticket. */
    }

    use case def BuyTicket {
        subject machine : Machine;
        actor traveller : Traveller;
        objective {
            doc /* The traveller leaves with a valid ticket. */
        }
    }
    use case def BuyReturnTicket :> BuyTicket;
    use case def Refund {
        subject machine : Machine;
        objective;
    }

    use case buyTicket : BuyTicket;
    use case buyReturn : BuyReturnTicket;
    use case renewPass : BuyTicket {
        objective {
            doc /* The traveller leaves with a pass for one more month. */
            frame quickPurchase;
        }
    }
    use case refund : Refund;
    use case complain {
        subject machine : Machine;
        include refund;
    }

    view usages : GeneralView {
        expose buyTicket;
        expose buyReturn;
        expose renewPass;
        expose refund;
        expose complain;
    }
    view withDefinition : GeneralView {
        expose BuyTicket;
        expose buyTicket;
    }
    view texts : GeneralView {
        expose quickPurchase;
        expose buyTicket;
        expose buyReturn;
        expose renewPass;
        expose refund;
        expose complain;
        render Views::asTreeDiagram {
            attribute showCompartments = false;
        }
    }
}
