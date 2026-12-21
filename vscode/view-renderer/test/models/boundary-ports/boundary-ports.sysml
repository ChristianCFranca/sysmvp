// Two contexts whose own ports carry an item from one to the other: the ports on the border of a
// box drawn with parts inside (see test/orientation.test.ts).
package BoundaryPorts {
    item def Parcel;
    item def Power;
    port def PowerPort { out item p : Power; }
    part def Supply { port powerOut : PowerPort; }
    part def Scanner { port powerIn : ~PowerPort; port parcelIn { in item p : Parcel; } }
    part def Shelf;

    part def SortingHall {
        port arrival { in item p : Parcel; }
        port dispatch { out item p : Parcel; }
        part supply : Supply;
        part scanner : Scanner;
        part shelf : Shelf;
        flow supply.powerOut.p to scanner.powerIn.p;
        flow arrival.p to scanner.parcelIn.p;
    }
    part def Depot {
        port arrival { in item p : Parcel; }
        port dispatch { out item p : Parcel; }
        part shelf : Shelf;
    }
    // A flow joins features, not definitions: the hand-over runs between two parts typed by them.
    part hall : SortingHall;
    part depot : Depot;
    flow hall.dispatch to depot.arrival;

    view handover : StandardViewDefinitions::InterconnectionView {
        expose hall;
        expose depot;
    }
}
