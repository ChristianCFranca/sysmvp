package Trips {
    private import StandardViewDefinitions::*;

    part def Vehicle;
    requirement safeTrip { subject vehicle : Vehicle; }

    // Every kind with an action flow, with a compartment before its steps.
    action def ActionDef { attribute note; action step; first start then step; }
    action actionUsage { attribute note; action step; first start then step; }
    calc def CalcDef { attribute note; action step; first start then step; return result; }
    calc calcUsage { attribute note; action step; first start then step; return result; }
    case def CaseDef { subject vehicle : Vehicle; objective goal; action step; first start then step; }
    case caseUsage { subject vehicle : Vehicle; objective goal; action step; first start then step; }
    use case def UseCaseDef {
        subject vehicle : Vehicle;
        objective { doc /* Carry a passenger from one place to another, safely, on time and for a price known before the trip. */ }
        action step;
        first start then step;
    }
    use case useCaseUsage {
        subject vehicle : Vehicle;
        objective { doc /* Carry a passenger. */ }
        action step;
        first start then step;
    }
    use case inheritsObjective : UseCaseDef { subject vehicle; action last; first start then last; }
    analysis def AnalysisDef {
        subject vehicle : Vehicle;
        objective { doc /* Find the fuel used. */ }
        action step;
        first start then step;
    }
    analysis analysisUsage {
        subject vehicle : Vehicle;
        objective { doc /* Find the fuel used. */ }
        action step;
        first start then step;
    }
    verification def VerificationDef {
        subject vehicle : Vehicle;
        objective { doc /* Show that the trip is safe. */ verify safeTrip; }
        action step;
        first start then step;
    }
    verification verificationUsage {
        subject vehicle : Vehicle;
        objective { doc /* Show that the trip is safe. */ verify safeTrip; }
        action step;
        first start then step;
    }

    // The steps come right under the name, at both levels or at one of them only.
    action plain {
        action inner { action step; first start then step; }
        action titled { attribute note; action step; first start then step; }
        first start then inner;
        first inner then titled;
    }

    state def Modes {
        attribute note;
        state driving { attribute speed; state cruising; }
        state parked { state locked; }
        transition first driving then parked;
    }

    view flows : ActionFlowView {
        expose ActionDef; expose actionUsage; expose CalcDef; expose calcUsage;
        expose CaseDef; expose caseUsage; expose UseCaseDef; expose useCaseUsage; expose inheritsObjective;
        expose AnalysisDef; expose analysisUsage; expose VerificationDef; expose verificationUsage;
        expose plain;
    }
    view cases : GeneralView {
        expose CaseDef; expose caseUsage; expose UseCaseDef; expose useCaseUsage; expose inheritsObjective;
        expose AnalysisDef; expose analysisUsage; expose VerificationDef; expose verificationUsage;
        expose safeTrip;
    }
    view texts : GeneralView {
        expose analysisUsage; expose verificationUsage; expose caseUsage; expose safeTrip;
        render Views::asTreeDiagram { attribute showCompartments = false; }
    }
    view modes : StateTransitionView { expose Modes; }
}
