// A Grid View whose two exposes name the same elements: a square matrix of how the concerns of a
// kettle conflict with each other (SysML v2 9.2.20.2.5).
package KettleConcerns {
    private import StandardViewDefinitions::*;

    metadata def <conflict> ConflictMarker {
        :> annotatedElement : SysML::Dependency;
    }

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
        concern def QuietMorning {
            doc /* The kettle does not wake the house. */
        }
    }

    package Conflicts {
        #conflict dependency cookVersusParent from Concerns::FastBoiling to Concerns::ChildSafety {
            doc /* Faster boiling needs a hotter surface. */
        }
        #conflict dependency parentVersusBuyer from Concerns::ChildSafety to Concerns::LowPrice {
            doc /* An insulated wall costs more. */
        }
    }

    view conflicts : GridView {
        expose Concerns::*;
        expose Concerns::*;
    }
    // Relationships are cells, never columns: the view says so instead of showing an empty grid.
    view noColumns : GridView {
        expose Concerns::*;
        expose Conflicts::*;
    }
}
