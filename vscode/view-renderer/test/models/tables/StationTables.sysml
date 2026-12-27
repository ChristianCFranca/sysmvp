// Tables with columns the rendering declares: each `columnView` exposes an attribute, or the text of
// a metadata definition, and the cells say what it is in the element of the row.
package StationTables {
    private import StandardViewDefinitions::*;
    private import Views::*;
    private import ModelingMetadata::*;

    metadata def Marker;

    package Context {
        part def Station {
            doc /* Measures the weather at an airfield. */
            attribute mass default = 2.5;
            attribute power;
            attribute dailyReports = 24 * 4;
        }
    }

    package Design {
        part chosen : Context::Station {
            @Rationale { text = "The certified sensor keeps the review short, and its price fits the budget of the airfield."; }
            attribute :>> power = 130;
        }
        part spare : Context::Station {
            @Issue { text = "Its supplier has not confirmed the delivery."; }
            @Marker;
            attribute :>> power = 150;
            attribute :>> mass = 3;
        }
    }

    package TableViews {
        rendering figureColumns :> asElementTable {
            view mass ordered :> columnView { expose Context::Station::mass; }
            view power ordered :> columnView { expose Context::Station::power; }
            view reports ordered :> columnView { expose Context::Station::dailyReports; }
        }
        view figures : GridView {
            expose Design::*;
            render figureColumns;
        }
        rendering decisionColumns :> asElementTable {
            view rationale ordered :> columnView { expose Rationale::text; }
            view issue ordered :> columnView { expose Issue::text; }
        }
        view decisions : GridView {
            expose Design::*[@Rationale or @Issue];
            render decisionColumns;
        }
        view cards : GeneralView {
            expose Design::*;
        }
    }
}
