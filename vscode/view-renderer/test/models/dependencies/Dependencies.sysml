package Dependencies {
    doc /* Dependency notation fixture of the fork renderer: a plain dependency and a refinement. */
    private import ModelingMetadata::*;
    private import StandardViewDefinitions::*;

    requirement def QuickStop {
        doc /* The tram shall stop quickly. */
    }
    use case def StopTram;
    part def BrakeLibrary;

    #refinement dependency from StopTram to QuickStop;
    dependency from StopTram to BrakeLibrary;

    view trace : GeneralView {
        expose QuickStop;
        expose StopTram;
        expose BrakeLibrary;
    }
}
