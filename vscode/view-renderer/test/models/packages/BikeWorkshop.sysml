// A bicycle workshop. Its packages use each other, so some lines between them run against the
// direction the view reads in, and a feature is redefined that other parts in the view inherit.
package BikeWorkshop {
    private import StandardViewDefinitions::GeneralView;

    package Bikes {
        part def Pedal;
        part def Bike {
            part pedals : Pedal[1..2];
        }
        // `pedals` is the name of the feature it redefines (SysML v2 7.6.5).
        part def Unicycle :> Bike {
            part redefines pedals[1];
        }
        part def RollerBike :> Tools::Stand;
    }
    package Tools {
        part def Stand;
        part def TestBike :> Bikes::Bike;
    }
    // Two bicycles, each with the pedals it inherits.
    part def Tandem {
        part front : Bikes::Bike;
        part rear : Bikes::Bike;
    }

    package Wishes {
        concern lightFrame;
        concern strongFrame;
        concern cheapFrame;
        concern quickRepair;
    }
    package TradeOffs {
        private import Metaobjects::SemanticMetadata;
        private import Wishes::*;
        abstract connection def TradeOff;
        abstract connection tradeOffs : TradeOff[0..*] nonunique;
        metadata def <tradeoff> TradeOffMetadata :> SemanticMetadata {
            :> annotatedElement : SysML::ConnectionUsage;
            :>> baseType = tradeOffs meta SysML::ConnectionUsage;
        }
        package Found {
            #tradeoff connection tubes connect (lightFrame, strongFrame, cheapFrame);
            #tradeoff connection welds connect strongFrame to quickRepair;
        }
    }

    view bothWays : GeneralView { expose Bikes::**; expose Tools::**; }
    view redefinition : GeneralView { expose Bikes::Bike; expose Bikes::Unicycle; expose Tandem; }
    view redefinedOutside : GeneralView { expose Bikes::Unicycle; expose Tandem; }
    view dotElsewhere : GeneralView { expose Wishes::**; expose TradeOffs::Found::**; }
}
