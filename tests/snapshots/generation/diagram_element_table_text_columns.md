# META
~~~ini
description=A column that exposes the documentation of the abstract syntax takes the place of the text column under its own name, and one that exposes the text of requirements is empty for any other element; a column of the concerns a requirement frames names them
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_element_table_text_columns.md
viewQualifiedName=Kiosks::described
~~~
# SOURCE
~~~sysml
package Kiosks {
    private import StandardViewDefinitions::*;
    private import Views::*;
    package Specification {
        requirement def Quiet {
            doc /* The kiosk makes less than 40 dB. */
        }
        requirement quietAtNight : Quiet;
        concern noise;
        concern queue;
        requirement fast {
            frame concern queue;
            frame concern noise;
            doc /* A sale takes less than a minute. */
        }
        requirement undecided;
        part kiosk {
            doc /* It stands in the hall. */
        }
        part mast;
    }
    view described : GridView {
        expose Specification::*;
        render asElementTable {
            view Description ordered :> columnView { expose SysML::Element::documentation; }
            view Requirement ordered :> columnView {
                expose SysML::RequirementUsage::text;
                expose SysML::RequirementDefinition::text;
            }
            view Concerns ordered :> columnView { expose Requirements::RequirementCheck::concerns; }
        }
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_element_table_text_columns.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:b81b69d0302c2f36a2d7da84134a4e1f274b95c858a75e073de11b86c098e825") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Views") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Specification")) (named (kind requirement-def) (name "Quiet")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "The kiosk makes less than 40 dB. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Specification")) (named (kind requirement) (name "fast")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "A sale takes less than a minute. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::noise"))) (kind frame) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::queue"))) (kind frame) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::kiosk"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind package) (name "Specification")) (named (kind part) (name "kiosk")) (anonymous (kind documentation) (ordinal 0))))) (kind documentation) (membership (kind owning) (visibility default)) (documentation (doc (text "It stands in the hall. "))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::mast"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::noise"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::queue"))) (kind concern) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Quiet")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::undecided"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Specification")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (kind rendering) (membership (kind feature) (visibility default) (role view-rendering)) (authored (membership (kind feature) (visibility default) (role view-rendering)) (relationships (subsetting (reference "asElementTable")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Requirements::RequirementCheck::concerns")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "SysML::Element::documentation")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (kind view) (membership (kind feature) (visibility default)) (facts (modifiers ordered)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "columnView")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "SysML::RequirementUsage::text")))))
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "SysML::RequirementDefinition::text")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (kind featureTyping) (ordinal 0))
      (authored-target "Quiet")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0))
      (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Specification")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Requirements::RequirementCheck::concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "SysML::Element::documentation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (kind subsetting) (ordinal 0))
      (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "SysML::RequirementUsage::text")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementUsage::text")))))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "SysML::RequirementDefinition::text")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementDefinition::text")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (kind subsetting) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementUsage::text"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementDefinition::text"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::noise"))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::noise"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::noise"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::queue"))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::queue"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::queue"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::kiosk"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::mast"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::noise"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::queue"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::undecided"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::noise")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::subrequirements")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::constraints")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast::queue")))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::fast")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::constraints")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::subrequirements")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck::constraints")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::kiosk")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::mast")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::noise")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::queue")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight")))
      (type (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::undecided")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described")))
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
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::Rendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::TabularRendering")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View::viewRendering")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::renderings")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (source inherited) (from (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))))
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
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")))))
    )
    (declaration (id (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")))))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 2 19) (end 2 27)) (probe (position 2 19))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "Views")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 7 35) (end 7 40)) (probe (position 7 35))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::quietAtNight"))) (kind featureTyping) (ordinal 0) (authored-target "Quiet")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification::Quiet")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 21 21) (end 21 29)) (probe (position 21 21))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::described"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 23 15) (end 23 29)) (probe (position 23 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0))))) (kind subsetting) (ordinal 0) (authored-target "asElementTable")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 22 15) (end 22 31)) (probe (position 22 15))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Specification")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_element_table_text_columns.md") (qualified-name "Kiosks::Specification")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 29 37) (end 29 47)) (probe (position 29 37))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 29 57) (end 29 97)) (probe (position 29 57))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Concerns")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Requirements::RequirementCheck::concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 24 40) (end 24 50)) (probe (position 24 40))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 24 60) (end 24 89)) (probe (position 24 60))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Description")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "SysML::Element::documentation")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/ker_ml.md") (qualified-name "KerML::Root::Element::documentation")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 25 40) (end 25 50)) (probe (position 25 40))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement"))))) (kind subsetting) (ordinal 0) (authored-target "columnView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::asElementTable::columnView")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 26 23) (end 26 52)) (probe (position 26 23))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "SysML::RequirementUsage::text")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementUsage::text")))))
    )
  )
  (query (document "memory://snapshot/diagram_element_table_text_columns.md") (range (start 27 23) (end 27 57)) (probe (position 27 23))
    (reference (id (source (node (document "memory://snapshot/diagram_element_table_text_columns.md") (path (named (kind package) (name "Kiosks")) (named (kind view) (name "described")) (anonymous (kind rendering) (ordinal 0)) (named (kind view) (name "Requirement")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "SysML::RequirementDefinition::text")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::RequirementDefinition::text")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:7bb5e30acbb8ec84c358e2df45bad88cc2be6f2885498ce18bae846a7c370c95",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_element_table_text_columns.md",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/views.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        4,
        24,
        4,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        20,
        7,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        35,
        7,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        16,
        8,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        16,
        9,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        20,
        10,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        20,
        15,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        13,
        16,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        13,
        19,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        9,
        21,
        18
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::Quiet"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::fast"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::kiosk"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::mast"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::noise"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::queue"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::quietAtNight"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::Specification::undecided"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::described"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::described::::Concerns"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::described::::Description"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kiosks::described::::Requirement"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Views::asElementTable"
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "typing",
      "source": 6
    }
  ],
  "selectedView": {
    "reference": 8,
    "kind": "grid-view",
    "name": "described",
    "source": 9
  },
  "rendering": {
    "kind": "element-table",
    "status": "supported",
    "target": 12
  },
  "elementTable": {
    "columns": [
      {
        "kind": "identifier"
      },
      {
        "kind": "name"
      },
      {
        "kind": "view",
        "reference": 10,
        "name": "Description"
      },
      {
        "kind": "view",
        "reference": 11,
        "name": "Requirement"
      },
      {
        "kind": "view",
        "reference": 9,
        "name": "Concerns"
      }
    ],
    "rows": [
      {
        "reference": 0,
        "source": 0,
        "cells": [
          null,
          "Quiet",
          "The kiosk makes less than 40 dB.",
          "The kiosk makes less than 40 dB.",
          null
        ]
      },
      {
        "reference": 6,
        "source": 1,
        "cells": [
          null,
          "quietAtNight",
          "The kiosk makes less than 40 dB.",
          "The kiosk makes less than 40 dB.",
          null
        ]
      },
      {
        "reference": 4,
        "source": 3,
        "cells": [
          null,
          "noise",
          null,
          null,
          null
        ]
      },
      {
        "reference": 5,
        "source": 4,
        "cells": [
          null,
          "queue",
          null,
          null,
          null
        ]
      },
      {
        "reference": 1,
        "source": 5,
        "cells": [
          null,
          "fast",
          "A sale takes less than a minute.",
          "A sale takes less than a minute.",
          "queue, noise"
        ]
      },
      {
        "reference": 7,
        "source": 6,
        "cells": [
          null,
          "undecided",
          null,
          null,
          null
        ]
      },
      {
        "reference": 2,
        "source": 7,
        "cells": [
          null,
          "kiosk",
          "It stands in the hall.",
          null,
          null
        ]
      },
      {
        "reference": 3,
        "source": 8,
        "cells": [
          null,
          "mast",
          null,
          null,
          null
        ]
      }
    ]
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "typing",
        "navigation": 2,
        "origin": 0,
        "provenance": "authored",
        "reference": 13,
        "source": 0,
        "target": 3
      }
    ],
    "exposedRoots": [
      0,
      1,
      2,
      3,
      4,
      5,
      6,
      7
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [],
      "columns": [],
      "complete": false,
      "layout": "element-table",
      "rows": [
        3,
        6,
        7,
        1,
        2,
        5,
        4
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "quietAtNight",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:ed0f0ceb495012cdbe25b3ecd59f9c77ade76bb4f1911953211f607e402ce572",
        "reference": 6,
        "source": 1,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Quiet",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "documentation": [
          "A sale takes less than a minute."
        ],
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "fast",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:812559f39a15d7327d5ec7d8c95f762a7d2fc6624184e45216b62c025bed6ff6",
        "reference": 1,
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
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "undecided",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:33eacc0f525762a81ce6cf73965bf470f29bc74aa7eb9728aabc5d0b62d394f2",
        "reference": 7,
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
        "documentation": [
          "The kiosk makes less than 40 dB."
        ],
        "featureDirection": null,
        "metaclass": "RequirementDefinition",
        "multiplicity": null,
        "name": "Quiet",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:c10b873ed62dfae8f68fbfe7f37c4a3c2258d650d9a040264d5117e22b5aa8ff",
        "reference": 0,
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
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "mast",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:cc0737ed27ff58ebb19a5c0ec908b9aea113c7642d311cc4d86e60aba31eb051",
        "reference": 3,
        "source": 8,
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
        "name": "kiosk",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:09d5c031a4628d2caeb59bd252fd2465360e21769c21253c379139a9fb9b59fe",
        "reference": 2,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "noise",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:9ce923b3e84d9f5225cee9342d364ee5ca3e3bd8b95d9873a0a07c785fa09313",
        "reference": 4,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "queue",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:b31f24ba6802d6a497a40b58fec9dc1b7c744991c45425cfc1dd38c1cf2f4f93",
        "reference": 5,
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 2,
        "provenance": "authored",
        "reference": 14,
        "source": 0,
        "target": {
          "node": 3,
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
