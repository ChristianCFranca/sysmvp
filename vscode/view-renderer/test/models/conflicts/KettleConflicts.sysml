// Conflicts between the concerns of a kettle, as connections with a keyword of the project's own
// (`#conflict`): a connection has no direction and joins two concerns or more (SysML v2 7.13).
package KettleConflicts {
    private import StandardViewDefinitions::*;
    private import RequirementDerivation::*;

    package ConflictLibrary {
        private import Metaobjects::SemanticMetadata;

        abstract connection def Conflict {
            doc /* What cannot be fully met together. */
        }
        abstract connection conflicts : Conflict[0..*] nonunique;

        metadata def <conflict> ConflictMetadata :> SemanticMetadata {
            :> annotatedElement : SysML::ConnectionUsage;
            :>> baseType = conflicts meta SysML::ConnectionUsage;
        }
    }
    private import ConflictLibrary::*;

    package Concerns {
        concern <'CN-1'> fastBoiling {
            doc /* Water for one cup boils within two minutes. */
        }
        concern <'CN-2'> childSafety {
            doc /* A child who touches the kettle is not burnt. */
        }
        concern <'CN-3'> lowPrice {
            doc /* The kettle costs less than 30 euros. */
        }
        concern <'CN-4'> quietMorning {
            doc /* The kettle does not wake the house. */
        }
        concern <'CN-5'> longLife {
            doc /* The kettle lasts ten years. */
        }
    }

    package Conflicts {
        #conflict connection <'C-01'> speedSafetyPrice
            connect (Concerns::fastBoiling, Concerns::childSafety, Concerns::lowPrice) {
            doc /* A hotter surface needs insulation, which costs money. */
        }
        #conflict connection <'C-02'> speedNoise
            connect Concerns::fastBoiling to Concerns::quietMorning {
            doc /* Fast boiling is loud. */
        }
        // Without a keyword, a connection is not a mark of the matrix.
        connection plain connect Concerns::longLife to Concerns::lowPrice;
    }

    package Requirements {
        requirement <'R-1'> boilTime;
        requirement <'R-2'> heaterPower;
        requirement <'R-3'> wallTemperature;
        #derivation connection {
            end #original ::> boilTime;
            end #derive ::> heaterPower;
        }
        #conflict connection powerHeat connect heaterPower to wallTemperature;
    }

    view conflictMatrix : GridView {
        expose Concerns::*;
        expose Concerns::*;
    }
    view oneExpose : GridView {
        expose Concerns::*;
    }
    view requirementMatrix : GridView {
        expose Requirements::*;
        expose Requirements::*;
    }
    view everything : GridView {
        expose KettleConflicts::**;
        expose KettleConflicts::**;
        filter @SysML::ConcernUsage or @SysML::ConnectionUsage;
    }
    view conflictTable : GridView {
        expose Conflicts::*;
        render asElementTable;
    }
    private import Views::asElementTable;

    // The conflicts join the view because the concerns they relate are in it; `plain` does not.
    view conflictMap : GeneralView {
        expose Concerns::*;
    }
    view conflictsExposed : GeneralView {
        expose Concerns::*;
        expose Conflicts::*;
    }
    // Named ends, and an end that is a feature of another element.
    package Mixed {
        part kettle {
            requirement <'R-4'> quietBoil;
        }
        #conflict connection <'C-03'> named {
            end ::> Requirements::boilTime;
            end ::> Requirements::wallTemperature;
            end ::> kettle.quietBoil;
        }
        #conflict connection <'C-04'> chained
            connect Requirements::heaterPower to kettle.quietBoil;
    }
    view mixed : GeneralView {
        expose Requirements::*;
        expose Mixed::*;
    }
}
