package KettleTrace {
    private import ScalarValues::Real;

    concern def Safety;
    requirement <'N-1'> noBurns {
        doc /* The kettle must not burn its user. */
        frame concern safety : Safety;
    }
    requirement <'R-1'> shutOff {
        doc /* The kettle shall switch off at 100 °C. */
        requirement <'R-1.1'> signal { doc /* It shall click when it does. */ }
    }
    #derivation connection {
        end #original ::> noBurns;
        end #derive ::> shutOff;
    }
    requirement <'R-2'> quiet { doc /* The kettle shall be quiet. */ }

    action boil { action heat; action stop; }
    state heating { state on; }
    part kettle {
        part base { perform boil; exhibit heating; attribute power : Real; }
        part switch;
    }
    part spare;
    satisfy shutOff by boil;
    satisfy quiet by kettle.base;
    allocate kettle.base to kettle.switch;
    dependency from spare to shutOff;
    #conflict connection connect quiet to shutOff;
    metadata def <conflict> Conflict :> SemanticMetadata {
        :>> baseType = conflicts meta SysML::ConnectionUsage;
    }
    abstract connection conflicts [*] nonunique;
    private import Metaobjects::SemanticMetadata;
    private import RequirementDerivation::*;

    /** What the traceability window writes: Why above, How below, Related beside. */
    view shutOffTraceability : StandardViewDefinitions::GeneralView {
        expose shutOff;
        expose noBurns;
        expose noBurns::safety;
        expose shutOff::signal;
        expose boil;
        expose kettle::base;
        expose boil::heat;
        expose boil::stop;
        expose kettle::switch;
        expose quiet;
        expose spare;
        render Views::asTreeDiagram { attribute showCompartments = false; }
    }
    /** The same boxes with every compartment. */
    view withCompartments : StandardViewDefinitions::GeneralView {
        expose shutOff;
        expose boil;
        expose kettle::base;
        render Views::asTreeDiagram { attribute showCompartments = true; }
    }

    /** The arrows of 8.2.3.17, 8.2.3.18, 8.2.3.20 and 8.2.3.21 in any General View. */
    constraint def Cold;
    constraint cold : Cold;
    requirement safeUse { require shutOff; assume cold; }
    part pump { perform boil; exhibit heating; }
    view arrows : StandardViewDefinitions::GeneralView {
        expose pump;
        expose boil;
        expose heating;
        expose safeUse;
        expose shutOff;
        expose cold;
    }
}
