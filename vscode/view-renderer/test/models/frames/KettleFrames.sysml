// Which need frames which concern (SysML v2 7.21.3): by the definition of the concern, by a concern
// usage, or through a requirement definition.
package KettleFrames {
    private import StandardViewDefinitions::*;

    package Concerns {
        concern def FastBoiling {
            doc /* Water for one cup boils within two minutes. */
        }
        concern def ChildSafety {
            doc /* A child who touches the kettle is not burnt. */
        }
        concern def LowPrice {
            doc /* The kettle costs less than 30 euros. */
        }
        concern burnt : ChildSafety;
    }
    private import Concerns::*;

    requirement def SafetyNeed {
        frame concern safety : ChildSafety;
    }

    package Needs {
        requirement <'N-01'> boilQuickly {
            frame concern speed : FastBoiling;
        }
        requirement <'N-02'> safeToTouch {
            frame burnt;
        }
        requirement <'N-03'> safeForToddlers : SafetyNeed;
        // A new concern with the name of a definition: SysMVP warns, and the cell stays empty.
        requirement <'N-04'> cheap {
            frame concern LowPrice;
        }
    }

    // `frame burnt;` is an arrow to the concern (8.2.3.21); a framed concern with a type of its own
    // stays in the compartment, as there is no arrow to a definition.
    view frameArrows : GeneralView {
        expose Needs::*;
        expose Concerns::*;
    }
    // Every kind of framer, and an arrow into a drawn package.
    package Overview {
        package Noise {
            concern sleepingHouse;
            requirement quietLid {
                frame sleepingHouse;
            }
        }
        concern cold;
        viewpoint def Parents {
            frame cold;
        }
        viewpoint parents {
            frame cold;
        }
        requirement def WarmNeed {
            frame cold;
        }
        requirement warm : WarmNeed;
        requirement staysWarm {
            frame cold;
        }
        requirement quietSwitch {
            frame Noise::sleepingHouse;
        }
    }
    view framers : GeneralView {
        expose Overview::*;
    }
    // An arrow into a package that draws another element: ELK's default placement fails on it.
    view intoPackage : GeneralView {
        expose Overview::quietSwitch;
        expose Overview::Noise;
    }
    view needsToConcerns : GridView {
        expose Needs::*;
        expose Concerns::*[@SysML::ConcernDefinition];
    }
    view needsToConcernUsages : GridView {
        expose Needs::*;
        expose Concerns::*[@SysML::ConcernUsage];
    }
}
