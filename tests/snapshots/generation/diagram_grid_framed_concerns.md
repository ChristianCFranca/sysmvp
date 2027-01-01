# META
~~~ini
description=A grid view relates a requirement to the concerns it frames: the definition that types a framed concern, the concern usage it references or subsets, or the definition of that usage when the view does not show the usage; inherited frames count, a redefined one replaces the inherited one, and an untyped frame relates to nothing. The view's filter does not have to name the framed concern usage
type=generate
libraries=standard
plugin=native:diagram
viewKind=grid-view
viewDocument=diagram_grid_framed_concerns.md
viewQualifiedName=Kettle::frames
~~~
# SOURCE
~~~sysml
package Kettle {
    private import StandardViewDefinitions::*;
    metadata def <need> NeedTag;
    package Concerns {
        concern def Speed;
        concern def Safety;
        concern def Burns :> Safety;
        concern def Price;
        #need concern shown : Speed;
    }
    private import Concerns::*;
    concern hidden : Safety;
    requirement def SafetyNeed { frame concern c : Safety; }
    package Needs {
        #need requirement typed { frame concern c : Speed; }
        #need requirement referenced { frame shown; }
        #need requirement subsetted { frame concern c :> shown; }
        #need requirement throughUsage { frame hidden; }
        #need requirement inherited : SafetyNeed;
        #need requirement redefined : SafetyNeed { frame concern c : Burns :>> SafetyNeed::c; }
        #need requirement twice { frame concern a : Speed; frame concern b : Safety; }
        #need requirement untyped { frame concern other; }
    }
    view frames : GridView {
        expose Needs::*;
        expose Concerns::*;
        filter @NeedTag or @SysML::ConcernDefinition;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/diagram_grid_framed_concerns.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:f81bc9b3c6b7a00ea6adc7f1e51e2c462ad8b9b7cba04ad65d55fee23d0fa3f2") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "Concerns") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (kind concern-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (subsetting (reference "Safety")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Price"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed"))) (kind concern-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (kind concern) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Speed")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (kind metadata-def) (membership (kind owning) (visibility default)) (facts (short-name "need")))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SafetyNeed")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (kind requirement) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "SafetyNeed")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Burns")) (redefinition (reference "SafetyNeed::c")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (kind frame) (membership (kind feature) (visibility default)) (effective-identification (name "shown") (short-name absent) (provenance requirement-constraint)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "shown")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (subsetting (reference "shown")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (kind frame) (membership (kind feature) (visibility default)) (effective-identification (name "hidden") (short-name absent) (provenance requirement-constraint)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "hidden")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Speed")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Safety")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Speed")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped"))) (kind requirement) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (metadataAnnotation (reference "need")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped::other"))) (kind frame) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed"))) (kind requirement-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (kind frame) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Safety")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "GridView")) (filterMetadataTest (reference "NeedTag")) (filterMetadataTest (reference "SysML::ConcernDefinition")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Needs")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "Concerns")))))
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (kind concern) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Safety")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (kind subsetting) (ordinal 0))
      (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (kind featureTyping) (ordinal 0))
      (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (kind featureTyping) (ordinal 0))
      (authored-target "SafetyNeed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (kind featureTyping) (ordinal 0))
      (authored-target "SafetyNeed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind featureTyping) (ordinal 0))
      (authored-target "Burns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind redefinition) (ordinal 0))
      (authored-target "SafetyNeed::c")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "shown")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (kind subsetting) (ordinal 0))
      (authored-target "shown")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "hidden")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (kind featureTyping) (ordinal 0))
      (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (kind featureTyping) (ordinal 0))
      (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (kind featureTyping) (ordinal 0))
      (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (kind featureTyping) (ordinal 0))
      (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind featureTyping) (ordinal 0))
      (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "NeedTag")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 1))
      (authored-target "SysML::ConcernDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConcernDefinition")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "Needs")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns")))))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (kind featureTyping) (ordinal 0))
      (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
  )
  (relationships
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (kind subsetting) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind redefinition) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (kind subsetting) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConcernDefinition"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 1)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Price"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag"))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::metadataItems"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped::other"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped::other"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped::other"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck::concerns"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (target (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))) (provenance implied))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (form view) (state unsupported) (start 26 15) (end 26 52))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Price")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (scopes any))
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
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metadata.md") (qualified-name "Metadata::MetadataItem")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/metaobjects.md") (qualified-name "Metaobjects::Metaobject")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")) (source direct))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (source inherited) (from (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced")))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (source inherited) (from (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted")))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (source inherited) (from (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage")))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (source inherited) (from (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden")) (scopes any feature))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (source direct))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (source direct))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (source direct))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0)))))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped::other")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementConstraintCheck")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited")) (scopes any))
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c")))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (source direct))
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
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any))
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
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames")))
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
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames")))
    )
    (declaration (id (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden")))
      (type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (provenance authored))
      (effective-type (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::ConstraintCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/constraints.md") (qualified-name "Constraints::constraintChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::BooleanEvaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::booleanEvaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::ConcernCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::concernChecks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::RequirementCheck")) (source inherited) (from (node (document "memory://snapshot/sysml.library/requirements.md") (qualified-name "Requirements::requirementChecks"))))
      (supertype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")) (scopes any))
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
      (subtype (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0)))) (scopes any feature))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::referenced"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::throughUsage"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
  (annotation (element (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::untyped"))) (form prefix-keyword) (definition (resolved (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 10 19) (end 10 30)) (probe (position 10 19))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (anonymous (kind import) (ordinal 1))))) (kind namespaceImport) (ordinal 0) (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 6 29) (end 6 35)) (probe (position 6 29))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns"))) (kind subsetting) (ordinal 0) (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 8 30) (end 8 35)) (probe (position 8 30))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown"))) (kind featureTyping) (ordinal 0) (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 8 9) (end 8 13)) (probe (position 8 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Concerns")) (named (kind concern) (name "shown")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 18 38) (end 18 48)) (probe (position 18 38))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::inherited"))) (kind featureTyping) (ordinal 0) (authored-target "SafetyNeed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 18 9) (end 18 13)) (probe (position 18 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "inherited")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 19 38) (end 19 48)) (probe (position 19 38))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined"))) (kind featureTyping) (ordinal 0) (authored-target "SafetyNeed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 19 9) (end 19 13)) (probe (position 19 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "redefined")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 19 69) (end 19 74)) (probe (position 19 69))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind featureTyping) (ordinal 0) (authored-target "Burns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Burns")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 19 79) (end 19 92)) (probe (position 19 79))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::redefined::c"))) (kind redefinition) (ordinal 0) (authored-target "SafetyNeed::c")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 15 45) (end 15 50)) (probe (position 15 45))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "shown")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 15 9) (end 15 13)) (probe (position 15 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "referenced")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 16 9) (end 16 13)) (probe (position 16 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "subsetted")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 16 57) (end 16 62)) (probe (position 16 57))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::subsetted::c"))) (kind subsetting) (ordinal 0) (authored-target "shown")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::shown")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 17 47) (end 17 53)) (probe (position 17 47))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind frame) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "hidden")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 17 9) (end 17 13)) (probe (position 17 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "throughUsage")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 20 9) (end 20 13)) (probe (position 20 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "twice")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 20 52) (end 20 57)) (probe (position 20 52))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::a"))) (kind featureTyping) (ordinal 0) (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 20 77) (end 20 83)) (probe (position 20 77))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::twice::b"))) (kind featureTyping) (ordinal 0) (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 14 9) (end 14 13)) (probe (position 14 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "typed")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 14 52) (end 14 57)) (probe (position 14 52))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs::typed::c"))) (kind featureTyping) (ordinal 0) (authored-target "Speed")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Speed")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 21 9) (end 21 13)) (probe (position 21 9))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind package) (name "Needs")) (named (kind requirement) (name "untyped")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "need")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 12 51) (end 12 57)) (probe (position 12 51))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::SafetyNeed::c"))) (kind featureTyping) (ordinal 0) (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 23 18) (end 23 26)) (probe (position 23 18))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind featureTyping) (ordinal 0) (authored-target "GridView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::GridView")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 26 16) (end 26 23)) (probe (position 26 16))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 0) (authored-target "NeedTag")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::NeedTag")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 26 28) (end 26 52)) (probe (position 26 28))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::frames"))) (kind filterMetadataTest) (ordinal 1) (authored-target "SysML::ConcernDefinition")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/sys_ml.md") (qualified-name "SysML::Systems::ConcernDefinition")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 24 15) (end 24 23)) (probe (position 24 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "Needs")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Needs")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 25 15) (end 25 26)) (probe (position 25 15))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (path (named (kind package) (name "Kettle")) (named (kind view) (name "frames")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "Concerns")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns")))))
    )
  )
  (query (document "memory://snapshot/diagram_grid_framed_concerns.md") (range (start 11 21) (end 11 27)) (probe (position 11 21))
    (reference (id (source (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::hidden"))) (kind featureTyping) (ordinal 0) (authored-target "Safety")
      (outcome (status resolved) (target (node (document "memory://snapshot/diagram_grid_framed_concerns.md") (qualified-name "Kettle::Concerns::Safety")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:6eb5d346d2c668e97ba671eca1068f14856fbe93c27b49329a06c6c058e820c1",
  "documents": [
    {
      "uri": "memory://snapshot/diagram_grid_framed_concerns.md",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        4,
        20,
        4,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        20,
        5,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        20,
        6,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        29,
        6,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        20,
        7,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        22,
        8,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        30,
        8,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        47,
        12,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        51,
        12,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        26,
        14,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        48,
        14,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        52,
        14,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        26,
        15,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        39,
        15,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        45,
        15,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        26,
        16,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        52,
        16,
        53
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        57,
        16,
        62
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        26,
        17,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        41,
        17,
        54
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        47,
        17,
        53
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        26,
        18,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        38,
        18,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        26,
        19,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        38,
        19,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        65,
        19,
        66
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        69,
        19,
        74
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        79,
        19,
        92
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        26,
        20,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        48,
        20,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        52,
        20,
        57
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        73,
        20,
        74
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        77,
        20,
        83
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        26,
        21,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        9,
        23,
        15
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::Burns"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::Price"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::Safety"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::Speed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Concerns::shown"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::inherited"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::redefined"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::redefined::c"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::referenced"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::referenced::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::subsetted"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::subsetted::c"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::throughUsage"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::throughUsage::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::twice"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::twice::a"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::twice::b"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::typed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::typed::c"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::Needs::untyped"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::SafetyNeed"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::SafetyNeed::c"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::frames"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "Kettle::hidden"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ConcernUsage",
      "ownerQualifiedName": "Kettle::Needs::referenced",
      "source": 13,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "ConcernUsage",
      "ownerQualifiedName": "Kettle::Needs::throughUsage",
      "source": 19,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "subsetting",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "subsetting",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "frame",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "typing",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "frame",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "frame",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "redefinition",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "redefinition",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "frame",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "reference-subsetting",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "referenceSubsetting",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "frame",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "subsetting",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "subsetting",
      "source": 11
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "frame",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "referenceSubsetting",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "frame",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "frame",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "typing",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "typing",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "frame",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "typing",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "typing",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "typing",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "typing",
      "source": 21
    }
  ],
  "selectedView": {
    "reference": 22,
    "kind": "grid-view",
    "name": "frames",
    "source": 34
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "typing",
        "navigation": 6,
        "origin": 20,
        "provenance": "authored",
        "reference": 28,
        "source": 20,
        "target": 18
      },
      {
        "kind": "subsetting",
        "navigation": 3,
        "origin": 16,
        "provenance": "authored",
        "reference": 26,
        "source": 16,
        "target": 19
      },
      {
        "kind": "frame",
        "navigation": 7,
        "origin": 0,
        "provenance": "implied",
        "reference": 29,
        "source": 11,
        "target": 19
      },
      {
        "kind": "typing",
        "navigation": 8,
        "origin": 0,
        "provenance": "authored",
        "reference": 55,
        "source": 0,
        "target": 19
      },
      {
        "kind": "frame",
        "navigation": 29,
        "origin": 6,
        "provenance": "authored",
        "reference": 46,
        "source": 5,
        "target": 18
      },
      {
        "kind": "typing",
        "navigation": 30,
        "origin": 6,
        "provenance": "authored",
        "reference": 48,
        "source": 6,
        "target": 18
      },
      {
        "kind": "frame",
        "navigation": 31,
        "origin": 7,
        "provenance": "authored",
        "reference": 47,
        "source": 5,
        "target": 19
      },
      {
        "kind": "typing",
        "navigation": 32,
        "origin": 7,
        "provenance": "authored",
        "reference": 50,
        "source": 7,
        "target": 19
      },
      {
        "kind": "frame",
        "navigation": 10,
        "origin": 9,
        "provenance": "authored",
        "reference": 52,
        "source": 8,
        "target": 18
      },
      {
        "kind": "typing",
        "navigation": 11,
        "origin": 9,
        "provenance": "authored",
        "reference": 53,
        "source": 9,
        "target": 18
      },
      {
        "kind": "frame",
        "navigation": 13,
        "origin": 2,
        "provenance": "authored",
        "reference": 38,
        "source": 1,
        "target": 20
      },
      {
        "kind": "reference-subsetting",
        "navigation": 14,
        "origin": 2,
        "provenance": "authored",
        "reference": 39,
        "source": 2,
        "target": 20
      },
      {
        "kind": "frame",
        "navigation": 25,
        "origin": 13,
        "provenance": "authored",
        "reference": 31,
        "source": 12,
        "target": 16
      },
      {
        "kind": "frame",
        "navigation": 25,
        "origin": 13,
        "provenance": "authored",
        "reference": 32,
        "source": 12,
        "target": 19
      },
      {
        "kind": "typing",
        "navigation": 26,
        "origin": 13,
        "provenance": "authored",
        "reference": 36,
        "source": 13,
        "target": 16
      },
      {
        "kind": "redefinition",
        "navigation": 27,
        "origin": 13,
        "provenance": "authored",
        "reference": 34,
        "source": 13,
        "target": 0
      },
      {
        "kind": "frame",
        "navigation": 16,
        "origin": 15,
        "provenance": "authored",
        "reference": 41,
        "source": 14,
        "target": 20
      },
      {
        "kind": "subsetting",
        "navigation": 17,
        "origin": 15,
        "provenance": "authored",
        "reference": 42,
        "source": 15,
        "target": 20
      },
      {
        "kind": "frame",
        "navigation": 19,
        "origin": 4,
        "provenance": "authored",
        "reference": 44,
        "source": 3,
        "target": 19
      }
    ],
    "exposedRoots": [
      1,
      3,
      5,
      8,
      10,
      11,
      12,
      14,
      16,
      17,
      18,
      19,
      20
    ],
    "kind": "grid-view",
    "metadata": {
      "cells": [
        {
          "column": 19,
          "edge": 2,
          "row": 11
        },
        {
          "column": 18,
          "edge": 4,
          "row": 5
        },
        {
          "column": 19,
          "edge": 6,
          "row": 5
        },
        {
          "column": 18,
          "edge": 8,
          "row": 8
        },
        {
          "column": 20,
          "edge": 10,
          "row": 1
        },
        {
          "column": 16,
          "edge": 12,
          "row": 12
        },
        {
          "column": 19,
          "edge": 13,
          "row": 12
        },
        {
          "column": 20,
          "edge": 16,
          "row": 14
        },
        {
          "column": 19,
          "edge": 18,
          "row": 3
        }
      ],
      "columns": [
        18,
        19,
        16,
        17,
        20
      ],
      "complete": true,
      "layout": "relationship-matrix",
      "rows": [
        8,
        1,
        14,
        3,
        11,
        12,
        5,
        10
      ]
    },
    "nodes": [
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "c",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:048a627734edc465ef04759dc7ac2dfc1e2b1578214f52bbf04099810c48300f",
        "reference": 21,
        "source": 7,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Safety",
              "reference": 2
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "referenced",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:488f43147804af829784f9070d324ba4efb4b3f6898135d183350d9c7207bad0",
        "reference": 8,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "shown",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:c40b578890d9882925b0ea70b511ba1f4e40f81530740fdea6882d9b35518009",
        "reference": 24,
        "source": 13,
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
        "name": "throughUsage",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:f71ee19c79c17a52837655c0ec13630c76f31b22d584fbfcbd9f16c997654850",
        "reference": 12,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "hidden",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:213156dd5c6f648d604ad456a315d14a8a1f40b96fb24ddcfaedeb09ae494380",
        "reference": 25,
        "source": 19,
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
        "name": "twice",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:faf259f292c38c26cd56aa2aa96f22e48b42deb33907341a8a43b924f909df4d",
        "reference": 14,
        "source": 28,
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
        "name": "a",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:bf0984d74b4478df91dc62af0532668efd86985efc4147afcf5f6ae95aa91035",
        "reference": 15,
        "source": 29,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Speed",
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "b",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:bfe2fd1e2ead573d78334575c98f3c51b1fc9f98f8360f3b9e32f6cac592cab8",
        "reference": 16,
        "source": 31,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Safety",
              "reference": 2
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "typed",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:fe5c147e64750f4fb754340e5ca43a01f97948ddada67d3877227f3114fb6a4d",
        "reference": 17,
        "source": 9,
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
        "name": "c",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:6127e96bee85747e2034008ac98fe90fb8e704acb1e8d8321487caab8fa66bc3",
        "reference": 18,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Speed",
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
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "untyped",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:5c4dff9cf9fc70e929b53087543c1027beb7559706847ae4df8a5805fa4d396d",
        "reference": 19,
        "source": 33,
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
        "name": "inherited",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:74fc91e72f5c73c7b4ff220714f77e688c5b767f4753f491dc4726a19b7fc7d3",
        "reference": 5,
        "source": 21,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "SafetyNeed",
              "reference": 20
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "redefined",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:abe542d63745e0987f741a33a5fc5986e13d1bcc115bd08905841942fb4d0e07",
        "reference": 6,
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "SafetyNeed",
              "reference": 20
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "c",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:497672ee9d47caca14cd86a6cd640efbdbf30c769f7798c47d88d58ffee8c3a2",
        "reference": 7,
        "source": 25,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Burns",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "RequirementUsage",
        "multiplicity": null,
        "name": "subsetted",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:f1b5cdb9a8f798171054156d64ef8cb142a67c9aa49a832d20120b0826f0f436",
        "reference": 10,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "c",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:1ae3e3154ffbe6131a611f95b2d746a40e79b480113891c0fe2bbd1d7b71e75b",
        "reference": 11,
        "source": 16,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "Burns",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:edc1da89802e749b18285000af60d679578f888dcbd441f307503e9f78705e5e",
        "reference": 0,
        "source": 2,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "Price",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:52938d1114d326599cbecd6daf69900b32c73406fe6dee10b8d6de31ed7ff5fc",
        "reference": 1,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "Speed",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:6d0df3200d30c7a1b38680d39aa846a52d1e94990c84638fb42d28ff38db927d",
        "reference": 3,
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
        "metaclass": "ConcernDefinition",
        "multiplicity": null,
        "name": "Safety",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:d5c6390c54d27695a4f6b15da1aa43b7545d2b338fa645498055cf4ee0de5815",
        "reference": 2,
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
        "metaclass": "ConcernUsage",
        "multiplicity": null,
        "name": "shown",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:2003e29bbcfc5c925392195ece49d9284c833742f33a4e530055e12b5436d603",
        "reference": 4,
        "source": 5,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Speed",
              "reference": 3
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 6,
        "provenance": "authored",
        "reference": 28,
        "source": 20,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "subsetting",
        "navigation": 3,
        "provenance": "authored",
        "reference": 27,
        "source": 16,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 8,
        "provenance": "authored",
        "reference": 56,
        "source": 0,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 22,
        "provenance": "authored",
        "reference": 30,
        "source": 11,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 24,
        "provenance": "authored",
        "reference": 33,
        "source": 12,
        "target": {
          "reference": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 30,
        "provenance": "authored",
        "reference": 49,
        "source": 6,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 32,
        "provenance": "authored",
        "reference": 51,
        "source": 7,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 11,
        "provenance": "authored",
        "reference": 54,
        "source": 9,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 14,
        "provenance": "authored",
        "reference": 40,
        "source": 2,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 26,
        "provenance": "authored",
        "reference": 37,
        "source": 13,
        "target": {
          "node": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 27,
        "provenance": "authored",
        "reference": 35,
        "source": 13,
        "target": {
          "node": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "subsetting",
        "navigation": 17,
        "provenance": "authored",
        "reference": 43,
        "source": 15,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 20,
        "provenance": "authored",
        "reference": 45,
        "source": 4,
        "target": {
          "reference": 23,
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
