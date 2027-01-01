package FerryCases {
    private import StandardViewDefinitions::*;
    private import ScalarValues::*;

    part def Ferry;
    part def Passenger;

    use case def Board {
        subject ferry : Ferry;
        actor traveller : Passenger;
    }

    use case payFare {
        subject ferry : Ferry;
        actor traveller : Passenger;
    }

    // Steps of a use case that are use cases: one included by its definition, one nested with its
    // own flow, one included by reference.
    use case def CrossRiver {
        subject ferry : Ferry;
        actor traveller : Passenger;
        first start;
        then include use case board : Board {
            subject ferry;
            actor :>> traveller = CrossRiver::traveller;
        }
        then use case sail {
            first start;
            then action castOff;
            then action moor;
            then done;
        }
        then include payFare {
            subject ferry;
            actor :>> traveller = CrossRiver::traveller;
        }
        then done;
    }

    // Steps of a use case that are actions, with control nodes (SysML Annex A, Figure 67).
    use case evacuate {
        subject ferry : Ferry;
        action soundAlarm;
        action lowerBoats;
        action headCount;
        first start;
        then fork split;
            then soundAlarm;
            then lowerBoats;
        join gather;
        first soundAlarm then gather;
        first lowerBoats then gather;
        first gather then headCount;
        first headCount then done;
    }

    // The other cases, and calculations, are actions too.
    case def Inquiry {
        subject ferry : Ferry;
        first start;
        then action interview;
        then done;
    }

    analysis def StabilityAnalysis {
        subject ferry : Ferry;
        in load : Real;
        out margin : Real;
        calc heel { in load : Real; return angle : Real; }
        action compare;
        first start then heel;
        first heel then compare;
        first compare then done;
        bind load = heel.load;
    }

    verification def StabilityTest {
        subject ferry : Ferry;
        first start;
        then action tilt;
        then action measure;
        then done;
    }

    calc def FuelUse {
        in distance : Real;
        return litres : Real;
        calc scale { in length : Real; return burnt : Real; }
        bind distance = scale.length;
        bind litres = scale.burnt;
    }

    // A case as a step of an action.
    action def Season {
        first start;
        then use case crossing : CrossRiver;
        then done;
    }

    view crossing : ActionFlowView { expose CrossRiver::**; }
    view evacuation : ActionFlowView { expose evacuate; }
    view inquiry : ActionFlowView { expose Inquiry; }
    view stability : ActionFlowView { expose StabilityAnalysis; }
    view stabilityTest : ActionFlowView { expose StabilityTest; }
    view fuelUse : ActionFlowView { expose FuelUse; }
    view season : ActionFlowView { expose Season; }
}
