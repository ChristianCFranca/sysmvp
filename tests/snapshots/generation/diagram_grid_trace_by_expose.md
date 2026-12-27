# META
~~~ini
description=A grid view with two exposes and no rendering is a traceability matrix: the first expose on the rows, the second on the columns, with untraced elements, feature chain ends and prefix keywords
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_grid_trace_by_expose.md
viewQualifiedName=Trace::Views::requirementsToDesign
~~~
# SOURCE
~~~sysml
package Trace {
    private import StandardViewDefinitions::*;
    private import RequirementDerivation::*;
    private import ModelingMetadata::*;
    package Requirements {
        requirement <'R-01'> power;
        requirement <'R-02'> shutOff;
        requirement <'R-03'> noise;
    }
    package Design {
        part def Kettle {
            part heater;
            part thermostat;
        }
        part kettle : Kettle;
        action def Heat;
        use case def BoilWater;
    }
    package Links {
        satisfy Requirements::power by Design::kettle.heater;
        satisfy Requirements::shutOff by Design::kettle.thermostat;
        #refinement dependency Design::Heat to Design::BoilWater;
    }
    package Views {
        view requirementsToDesign : GridView {
            expose Requirements::**;
            expose Design::**;
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_grid_trace_by_expose.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:9a793ab9bcd11b6454842b7cace20260ec4af04d5ebf492655632db1170be9f3") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "RequirementDerivation") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 2))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "ModelingMetadata") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat"))) (kind action-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Kettle")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Links"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Requirements::power")) (satisfyTarget (reference "Design::kettle::heater")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfy) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (satisfySource (reference "Requirements::shutOff")) (satisfyTarget (reference "Design::kettle::thermostat")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependency) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (dependencyClient (reference "Design::Heat")) (dependencySupplier (reference "Design::BoilWater")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "refinement")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::noise"))) (kind requirement) (membership (kind feature) (visibility default)) (facts (short-name "R-03")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power"))) (kind requirement) (membership (kind feature) (visibility default)) (facts (short-name "R-01")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff"))) (kind requirement) (membership (kind feature) (visibility default)) (facts (short-name "R-02")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Requirements")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Design")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "RequirementDerivation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/requirement_derivation.md") (qualified-name "RequirementDerivation")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 2))))) (kind namespaceImport) (ordinal 0))
      (authored-target "ModelingMetadata")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (kind featureTyping) (ordinal 0))
      (authored-target "Kettle")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0))
      (authored-target "Requirements::power")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0))
      (authored-target "Requirements::shutOff")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0))
      (authored-target "Design::kettle::heater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0))
      (authored-target "Design::kettle::thermostat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0))
      (authored-target "Design::Heat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0))
      (authored-target "Design::BoilWater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "refinement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata::Refinement")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Requirements")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "Design")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfySource) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0)))
    (relationship (kind satisfyTarget) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0)))
    (relationship (kind satisfyTarget) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0)))
    (relationship (kind dependencyClient) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0)))
    (relationship (kind dependencySupplier) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata::Refinement"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater"))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat"))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::noise"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater")))
      (featured-by (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat")))
      (featured-by (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle")))
      (type (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::assertedConstraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::trueEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::satisfiedRequirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))))
      (effective-type (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::metaobjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::metaobjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::noise")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign")))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata::Refinement")))))
)
~~~
# SATISFACTIONS
~~~sexpr
(satisfactions
  (satisfy (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (verdict no-constraint) (claim undecided))
  (satisfy (id (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (verdict no-constraint) (claim undecided))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 2 19) (end 2 43)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "RequirementDerivation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/requirement_derivation.md") (qualified-name "RequirementDerivation")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 3 19) (end 3 38)) (probe (position 3 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (anonymous (kind import) (ordinal 2))))) (kind namespaceImport) (ordinal 0) (authored-target "ModelingMetadata")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 14 22) (end 14 28)) (probe (position 14 22))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::kettle"))) (kind featureTyping) (ordinal 0) (authored-target "Kettle")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 19 16) (end 19 35)) (probe (position 19 16))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfySource) (ordinal 0) (authored-target "Requirements::power")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::power")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 20 16) (end 20 37)) (probe (position 20 16))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfySource) (ordinal 0) (authored-target "Requirements::shutOff")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements::shutOff")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 19 39) (end 19 60)) (probe (position 19 39))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 0))))) (kind satisfyTarget) (ordinal 0) (authored-target "Design::kettle::heater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::heater")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 20 41) (end 20 66)) (probe (position 20 41))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind satisfy) (ordinal 1))))) (kind satisfyTarget) (ordinal 0) (authored-target "Design::kettle::thermostat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Kettle::thermostat")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 21 31) (end 21 43)) (probe (position 21 31))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencyClient) (ordinal 0) (authored-target "Design::Heat")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::Heat")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 21 47) (end 21 64)) (probe (position 21 47))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0))))) (kind dependencySupplier) (ordinal 0) (authored-target "Design::BoilWater")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design::BoilWater")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 21 9) (end 21 19)) (probe (position 21 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Links")) (anonymous (kind dependency) (ordinal 0)) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "refinement")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/modeling_metadata.md") (qualified-name "ModelingMetadata::Refinement")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 24 36) (end 24 44)) (probe (position 24 36))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Views::requirementsToDesign"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 25 19) (end 25 35)) (probe (position 25 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Requirements")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Requirements")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_trace_by_expose.md") (range (start 26 19) (end 26 29)) (probe (position 26 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (path (named (kind package) (name "Trace")) (named (kind package) (name "Views")) (named (kind view) (name "requirementsToDesign")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "Design")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_trace_by_expose.md") (qualified-name "Trace::Design")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 16,
  "modelDigest": "blake3:3d4126c17f4d3fa9266cb03bf2420eb1fe7bc098808e7083bea711d8e699c4c2",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_grid_trace_by_expose.md",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/modeling_metadata.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        4,
        12,
        4,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        29,
        5,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        29,
        6,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        29,
        7,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        12,
        9,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        17,
        10,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        17,
        11,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        17,
        12,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        13,
        14,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        22,
        14,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        19,
        15,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        21,
        16,
        30
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        8,
        19,
        61
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        16,
        19,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        39,
        19,
        60
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        8,
        20,
        67
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        16,
        20,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        41,
        20,
        66
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        8,
        21,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        9,
        21,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        20,
        21,
        65
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        31,
        21,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        47,
        21,
        64
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        13,
        24,
        33
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::BoilWater"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::Heat"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::Kettle"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::Kettle::heater"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::Kettle::thermostat"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Design::kettle"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Links::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Links::::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Requirements"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Requirements::noise"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Requirements::power"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Requirements::shutOff"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Trace::Views::requirementsToDesign"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "ModelingMetadata::Refinement"
    },
    {
      "kind": "source-anchor",
      "metaclass": "Dependency",
      "ownerQualifiedName": "Trace::Links",
      "source": 20,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Trace::Links",
      "source": 12,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SatisfyRequirementUsage",
      "ownerQualifiedName": "Trace::Links",
      "source": 15,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "MetadataUsage",
      "ownerQualifiedName": "Trace::Links::",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "dependency",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "satisfy",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "satisfy",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "dependencyClient",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "dependencySupplier",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "satisfySource",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "satisfySource",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "satisfyTarget",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "satisfyTarget",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "metadataAnnotation",
      "source": 8
    }
  ],
  "selectedView": {
    "reference": 13,
    "kind": "grid-view",
    "name": "requirementsToDesign",
    "source": 23
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "satisfy",
        "navigation": 12,
        "origin": 6,
        "provenance": "authored",
        "reference": 20,
        "source": 13,
        "target": 2
      },
      {
        "kind": "satisfy",
        "navigation": 15,
        "origin": 7,
        "provenance": "authored",
        "reference": 21,
        "source": 12,
        "target": 3
      },
      {
        "kind": "dependency",
        "navigation": 21,
        "origin": 4,
        "provenance": "authored",
        "reference": 19,
        "source": 9,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 5,
        "provenance": "authored",
        "reference": 26,
        "source": 4,
        "target": 5
      },
      {
        "kind": "typing",
        "navigation": 9,
        "origin": 11,
        "provenance": "authored",
        "reference": 24,
        "source": 11,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 13,
        "provenance": "implied",
        "reference": 22,
        "source": 11,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 12,
        "provenance": "implied",
        "reference": 23,
        "source": 11,
        "target": 12
      }
    ],
    "exposedRoots": [
      0,
      1,
      2,
      3,
      8,
      9,
      10,
      11,
      14,
      15,
      16
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [
        {
          "column": 13,
          "edge": 0,
          "row": 2
        },
        {
          "column": 12,
          "edge": 1,
          "row": 3
        }
      ],
      "columns": [
        14,
        11,
        12,
        13,
        9,
        10
      ],
      "complete": true,
      "layout": "relationship-matrix",
      "rows": [
        2,
        3,
        1
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Package",
        "multiplicity": null,
        "name": "Requirements",
        "notationRole": "namespace",
        "owner": null,
        "presentationKey": "p:7051e8e58d93de84587b493c62771ab88cfee2f2d7d2a7c6b8eb95f122b9fc2c",
        "reference": 9,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "noise",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:c7b81c9d7c7c4aa1709fcf03438355f508cc380fe21c4ce0a35fb386fa236b5e",
        "reference": 10,
        "shortName": "R-03",
        "source": 3,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "power",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:85bef1028b8cb4cd3a1924e442f72f5f8fadaed48a5f1c56cefe809831f15e36",
        "reference": 11,
        "shortName": "R-01",
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "shutOff",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:3864f943a6b63fe19d7ee7861cdaa9780e9b633c18c26f8602469ca8f5f3a257",
        "reference": 12,
        "shortName": "R-02",
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "metadata",
            "members": [
              5
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Dependency",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:49ff8402826f48540797e3f3b3c7726db60d40750b9b42dbc89f4e6c3d11a7dc",
        "reference": 15,
        "source": 20,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "MetadataUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "annotation",
        "owner": 4,
        "prefixKeyword": "refinement",
        "presentationKey": "p:f9caed1c2b5428e2f69b76d86cbb5bcfe3fad1dda53ca3f714c4df8fdd784b23",
        "reference": 18,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:7aec41b8496d8f73dc67a998a0b8eeca19c1be9a0dd41aa695ab842f6310dc56",
        "reference": 16,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "the requirement has no constraint expression to evaluate"
          ],
          "verdict": "no-constraint"
        },
        "source": 12,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "SatisfyRequirementUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:a780194e1051e2ac9fed3986b5ef65b8f0cd162c498e3ec606fedfe5d77709e5",
        "reference": 17,
        "satisfaction": {
          "claimHolds": null,
          "reasons": [
            "the requirement has no constraint expression to evaluate"
          ],
          "verdict": "no-constraint"
        },
        "source": 15,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "Package",
        "multiplicity": null,
        "name": "Design",
        "notationRole": "namespace",
        "owner": null,
        "presentationKey": "p:632fedb02fb815cfb0b0393e3fc91a9debcef49fde5d8e4525b931cdfc482750",
        "reference": 0,
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionDefinition",
        "multiplicity": null,
        "name": "Heat",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:e9c5d9ae0ca264c74d0925600c1767c3978ce97c718682b47a1660b22ac32446",
        "reference": 2,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "BoilWater",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:230f3f0a4cf0762aff6e4c0543bcedc6c82a4625d834b97784e98062ad37349b",
        "reference": 1,
        "source": 11,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              13,
              12
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "kettle",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:41d6792f38019d6840afc32085454efe442779b9bad882dba415c921e75b2488",
        "reference": 6,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Kettle",
              "reference": 3
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "thermostat",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:3b2ddcaf089bd4c8ed68e9f870e2155723e9f86eea8e2b2234273fd1df6ad0b6",
        "reference": 5,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "heater",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:025ce37c43d48ac66dc003c1fa5a3181c06f7ef647054384a73d3c620d9955e7",
        "reference": 4,
        "source": 6,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartDefinition",
        "multiplicity": null,
        "name": "Kettle",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:8a95d7a9abd440c9afc449237648f8546f5b6e9224caa07d405396c006764bd5",
        "reference": 3,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "thermostat",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:27da14614ff4fa2c43279f07826864ebea10a3ab5e62214ea21bdf23b8b1a02a",
        "reference": 5,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "heater",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:745c5781143b474254a2ebd35b91d878628ad7ca512538057767751088b5c46e",
        "reference": 4,
        "source": 6,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "satisfySource",
        "navigation": 13,
        "provenance": "authored",
        "reference": 29,
        "source": 6,
        "target": {
          "node": 2,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfyTarget",
        "navigation": 14,
        "provenance": "authored",
        "reference": 31,
        "source": 6,
        "target": {
          "node": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfySource",
        "navigation": 16,
        "provenance": "authored",
        "reference": 30,
        "source": 7,
        "target": {
          "node": 3,
          "status": "resolved"
        }
      },
      {
        "kind": "satisfyTarget",
        "navigation": 17,
        "provenance": "authored",
        "reference": 32,
        "source": 7,
        "target": {
          "node": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencyClient",
        "navigation": 21,
        "provenance": "authored",
        "reference": 27,
        "source": 4,
        "target": {
          "node": 9,
          "status": "resolved"
        }
      },
      {
        "kind": "dependencySupplier",
        "navigation": 22,
        "provenance": "authored",
        "reference": 28,
        "source": 4,
        "target": {
          "node": 10,
          "status": "resolved"
        }
      },
      {
        "kind": "metadataAnnotation",
        "navigation": 19,
        "provenance": "authored",
        "reference": 33,
        "source": 5,
        "target": {
          "reference": 14,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 25,
        "source": 11,
        "target": {
          "node": 14,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "grid"
    }
  }
}

~~~
