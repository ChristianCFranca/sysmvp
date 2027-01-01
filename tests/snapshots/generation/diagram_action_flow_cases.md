# META
~~~ini
description=Cases and calculations are actions whose box holds an action flow: each definition and usage is a member of the view's actions, its `then` successions are drawn whatever case follows `then`, a use case's redefined start and done are its ends, an include is named and marked as one, and a result is an out parameter; SysML 2.0 8.2.3.19, 8.2.3.23 to 8.2.3.25, Annex A Figure 67
type=generate
libraries=standard
plugin=native:diagram
viewKind=action-flow-view
viewDocument=model.sysml
viewQualifiedName=CaseFlows::cases
require_no_diagnostics=true
require_complete_publication=true
~~~
# SOURCE
## model.sysml
~~~sysml
package CaseFlows {
    private import StandardViewDefinitions::*;
    attribute def Sig;
    use case target;

    use case def UseCaseBody {
        first start;
        then include use case declared;
        then include target;
        then use case nested { first start; then action inner; then done; }
        then case plain;
        then analysis study;
        then verification trial;
        then calc figure { return result; }
        then action last;
        then done;
    }
    use case useCase { first start; then use case step; then include target; then done; }
    case def CaseBody { first start; then use case step; then done; }
    case caseUsage { first start; then action step; then done; }
    analysis def AnalysisBody { first start; then calc step; then done; }
    analysis analysisUsage { first start; then action step; then done; }
    verification def VerificationBody { first start; then action step; then done; }
    verification verificationUsage { first start; then action step; then done; }
    calc def CalcBody { in x; first start; then action step; then done; return y; }
    calc calcUsage { first start; then action step; then done; return y; }
    action def ActionBody { first start; then use case step; then calc figure; then done; }

    view cases : ActionFlowView {
        expose UseCaseBody; expose useCase; expose CaseBody; expose caseUsage;
        expose AnalysisBody; expose analysisUsage; expose VerificationBody;
        expose verificationUsage; expose CalcBody; expose calcUsage; expose ActionBody;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/model.sysml"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:94cd7094d458ccafbe6d4eba88943f9f87aa881e141bae0a712ed46b358dc25a") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (kind action-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (kind calc) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (kind analysis-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (kind calc) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (kind calc-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::x"))) (kind parameter) (membership (kind feature) (visibility default)) (facts (direction in)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::y"))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (kind case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::Sig"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (kind use-case-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (kind use-case) (membership (kind feature) (visibility default)) (effective-identification (name "target") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "target")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (kind calc) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure::result"))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (kind case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (kind analysis) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (kind verification) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (kind verification-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (kind analysis) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (kind calc) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::y"))) (kind parameter) (membership (kind feature) (visibility default) (role return-parameter)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (kind case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ActionFlowView")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "UseCaseBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "useCase")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "CaseBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "caseUsage")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "AnalysisBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "analysisUsage")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "VerificationBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "verificationUsage")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "CalcBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "calcUsage")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "ActionBody")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (kind use-case) (membership (kind feature) (visibility default)) (effective-identification (name "target") (short-name absent) (provenance performed-action)) (authored (membership (kind feature) (visibility default)) (relationships (referenceSubsetting (reference "target")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (kind use-case) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (kind verification) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (succession (reference "start")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind then-continuation) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (thenTarget (reference "done")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (kind action) (membership (kind feature) (visibility default)) (facts (modifiers composite)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "target")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (kind featureTyping) (ordinal 0))
      (authored-target "ActionFlowView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "UseCaseBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0))
      (authored-target "useCase")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0))
      (authored-target "CaseBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0))
      (authored-target "caseUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (kind viewExpose) (ordinal 0))
      (authored-target "AnalysisBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (kind viewExpose) (ordinal 0))
      (authored-target "analysisUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (kind viewExpose) (ordinal 0))
      (authored-target "VerificationBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (kind viewExpose) (ordinal 0))
      (authored-target "verificationUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (kind viewExpose) (ordinal 0))
      (authored-target "CalcBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (kind viewExpose) (ordinal 0))
      (authored-target "calcUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (kind viewExpose) (ordinal 0))
      (authored-target "ActionBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0))
      (authored-target "target")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0))
      (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0))
      (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
  )
  (relationships
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind referenceSubsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0)))
    (relationship (kind thenTarget) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (target (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::x"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::y"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::y"))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::Sig"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure::result"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure::result"))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (target (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial"))) (target (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (target (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (target (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (target (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::y"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage"))) (provenance implied))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::y"))) (target (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (target (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step"))) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (target (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))) (provenance implied))
    (relationship (kind succession) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::figure")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::x")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody::y")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::Sig")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::declared")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure::result")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::figure")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::last")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested::inner")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::nested")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::plain")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::study")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody::trial")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::AnalysisCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/analysis_cases.md") (qualified-name "AnalysisCases::analysisCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage::y")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation::result")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases")))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0)))) (scopes any feature))
      (subtype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0)))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation::subcalculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case::subcases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::subUseCases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::useCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (source inherited) (from (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase")) (source inherited) (from (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::Calculation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/calculations.md") (qualified-name "Calculations::calculations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::Case")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/cases.md") (qualified-name "Cases::cases")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Evaluation")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::evaluations")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::VerificationCase")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/verification_cases.md") (qualified-name "VerificationCases::verificationCases")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensBefore")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::HappensLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Without")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::happensBeforeLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage::step")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (source inherited) (from (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances"))))
      (effective-type (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (source inherited) (from (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances"))))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::subactions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::actions")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::enclosedPerformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::Performance::subperformances")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/performances.md") (qualified-name "Performances::performances")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/model.sysml") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 26 34) (end 26 39)) (probe (position 26 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 26 84) (end 26 88)) (probe (position 26 84))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind action-def) (name "ActionBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 20 38) (end 20 43)) (probe (position 20 38))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 20 66) (end 20 70)) (probe (position 20 66))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis-def) (name "AnalysisBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 24 36) (end 24 41)) (probe (position 24 36))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 24 66) (end 24 70)) (probe (position 24 66))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc-def) (name "CalcBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 18 30) (end 18 35)) (probe (position 18 30))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 18 62) (end 18 66)) (probe (position 18 62))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case-def) (name "CaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 8 21) (end 8 27)) (probe (position 8 21))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "target")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 6 14) (end 6 19)) (probe (position 6 14))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 15 13) (end 15 17)) (probe (position 15 13))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 9 37) (end 9 42)) (probe (position 9 37))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 9 68) (end 9 72)) (probe (position 9 68))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case-def) (name "UseCaseBody")) (named (kind use-case) (name "nested")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 22 46) (end 22 51)) (probe (position 22 46))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 22 76) (end 22 80)) (probe (position 22 76))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification-def) (name "VerificationBody")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 21 35) (end 21 40)) (probe (position 21 35))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 21 65) (end 21 69)) (probe (position 21 65))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind analysis) (name "analysisUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 25 27) (end 25 32)) (probe (position 25 27))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 25 57) (end 25 61)) (probe (position 25 57))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind calc) (name "calcUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 19 27) (end 19 32)) (probe (position 19 27))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 19 57) (end 19 61)) (probe (position 19 57))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind case) (name "caseUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 28 17) (end 28 31)) (probe (position 28 17))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::cases"))) (kind featureTyping) (ordinal 0) (authored-target "ActionFlowView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::ActionFlowView")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 15) (end 29 26)) (probe (position 29 15))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "UseCaseBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::UseCaseBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 35) (end 29 42)) (probe (position 29 35))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 1))))) (kind viewExpose) (ordinal 0) (authored-target "useCase")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::useCase")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 51) (end 29 59)) (probe (position 29 51))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 2))))) (kind viewExpose) (ordinal 0) (authored-target "CaseBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CaseBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 68) (end 29 77)) (probe (position 29 68))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 3))))) (kind viewExpose) (ordinal 0) (authored-target "caseUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::caseUsage")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 30 15) (end 30 27)) (probe (position 30 15))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 4))))) (kind viewExpose) (ordinal 0) (authored-target "AnalysisBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::AnalysisBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 30 36) (end 30 49)) (probe (position 30 36))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 5))))) (kind viewExpose) (ordinal 0) (authored-target "analysisUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::analysisUsage")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 30 58) (end 30 74)) (probe (position 30 58))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 6))))) (kind viewExpose) (ordinal 0) (authored-target "VerificationBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::VerificationBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 15) (end 31 32)) (probe (position 31 15))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 7))))) (kind viewExpose) (ordinal 0) (authored-target "verificationUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::verificationUsage")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 41) (end 31 49)) (probe (position 31 41))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 8))))) (kind viewExpose) (ordinal 0) (authored-target "CalcBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::CalcBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 58) (end 31 67)) (probe (position 31 58))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 9))))) (kind viewExpose) (ordinal 0) (authored-target "calcUsage")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::calcUsage")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 76) (end 31 86)) (probe (position 31 76))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind view) (name "cases")) (anonymous (kind expose) (ordinal 10))))) (kind viewExpose) (ordinal 0) (authored-target "ActionBody")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::ActionBody")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 17 69) (end 17 75)) (probe (position 17 69))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind use-case) (ordinal 0))))) (kind referenceSubsetting) (ordinal 0) (authored-target "target")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CaseFlows::target")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 17 29) (end 17 34)) (probe (position 17 29))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 17 82) (end 17 86)) (probe (position 17 82))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind use-case) (name "useCase")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/use_cases.md") (qualified-name "UseCases::UseCase::done")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 23 43) (end 23 48)) (probe (position 23 43))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind succession) (ordinal 0))))) (kind succession) (ordinal 0) (authored-target "start")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::start")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 23 73) (end 23 77)) (probe (position 23 73))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CaseFlows")) (named (kind verification) (name "verificationUsage")) (anonymous (kind then-continuation) (ordinal 0))))) (kind thenTarget) (ordinal 0) (authored-target "done")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/actions.md") (qualified-name "Actions::Action::done")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:0dded2640f49268e3dbfd6618dfeadbb17cd985d26b87841890f6488a290f90d",
  "documents": [
    {
      "uri": "memory://snapshot/model.sysml",
      "sourceDomain": "workspace"
    },
    {
      "uri": "memory://snapshot/sysml.library/actions.md",
      "sourceDomain": "standard-library"
    },
    {
      "uri": "memory://snapshot/sysml.library/occurrences.md",
      "sourceDomain": "standard-library"
    },
    {
      "uri": "memory://snapshot/sysml.library/use_cases.md",
      "sourceDomain": "standard-library"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        5,
        17,
        5,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        8,
        6,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        14,
        6,
        19
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        30,
        7,
        38
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        13,
        8,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        21,
        8,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        22,
        9,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        31,
        9,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        37,
        9,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        56,
        9,
        61
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        63,
        9,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        68,
        9,
        72
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        18,
        10,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        22,
        11,
        27
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        26,
        12,
        31
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        18,
        13,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        34,
        13,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        20,
        14,
        24
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        8,
        15,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        15,
        13,
        15,
        17
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        13,
        17,
        20
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        23,
        17,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        29,
        17,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        50,
        17,
        54
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        61,
        17,
        76
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        69,
        17,
        75
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        77,
        17,
        87
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        82,
        17,
        86
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        13,
        18,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        24,
        18,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        30,
        18,
        35
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        51,
        18,
        55
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        57,
        18,
        67
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        62,
        18,
        66
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        9,
        19,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        21,
        19,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        27,
        19,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        46,
        19,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        52,
        19,
        62
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        57,
        19,
        61
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        17,
        20,
        29
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        32,
        20,
        44
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        38,
        20,
        43
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        55,
        20,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        61,
        20,
        71
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        66,
        20,
        70
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        13,
        21,
        26
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        29,
        21,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        35,
        21,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        54,
        21,
        58
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        60,
        21,
        70
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        65,
        21,
        69
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        21,
        22,
        37
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        40,
        22,
        52
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        46,
        22,
        51
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        65,
        22,
        69
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        71,
        22,
        81
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        76,
        22,
        80
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        17,
        23,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        37,
        23,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        43,
        23,
        48
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        62,
        23,
        66
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        68,
        23,
        78
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        73,
        23,
        77
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        13,
        24,
        21
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        27,
        24,
        28
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        30,
        24,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        36,
        24,
        41
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        55,
        24,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        61,
        24,
        71
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        66,
        24,
        70
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        79,
        24,
        80
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        9,
        25,
        18
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        21,
        25,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        27,
        25,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        46,
        25,
        50
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        52,
        25,
        62
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        57,
        25,
        61
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        70,
        25,
        71
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        15,
        26,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        28,
        26,
        40
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        34,
        26,
        39
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        55,
        26,
        59
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        71,
        26,
        77
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        79,
        26,
        89
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        84,
        26,
        88
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        9,
        28,
        14
      ]
    },
    {
      "document": 1,
      "range": [
        42,
        9,
        42,
        14
      ]
    },
    {
      "document": 1,
      "range": [
        42,
        16,
        42,
        22
      ]
    },
    {
      "document": 1,
      "range": [
        42,
        27,
        42,
        36
      ]
    },
    {
      "document": 1,
      "range": [
        49,
        9,
        49,
        13
      ]
    },
    {
      "document": 1,
      "range": [
        49,
        15,
        49,
        21
      ]
    },
    {
      "document": 1,
      "range": [
        49,
        26,
        49,
        33
      ]
    },
    {
      "document": 3,
      "range": [
        20,
        15,
        20,
        20
      ]
    },
    {
      "document": 3,
      "range": [
        20,
        22,
        20,
        29
      ]
    },
    {
      "document": 3,
      "range": [
        20,
        34,
        20,
        39
      ]
    },
    {
      "document": 3,
      "range": [
        27,
        15,
        27,
        19
      ]
    },
    {
      "document": 3,
      "range": [
        27,
        21,
        27,
        28
      ]
    },
    {
      "document": 3,
      "range": [
        27,
        33,
        27,
        37
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::ActionBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::ActionBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::ActionBody::figure"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::ActionBody::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::AnalysisBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::AnalysisBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::AnalysisBody::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CalcBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CalcBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CalcBody::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CalcBody::x"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CalcBody::y"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CaseBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CaseBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::CaseBody::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::declared"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::figure"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::figure::result"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::last"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::nested"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::nested::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::nested::inner"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::plain"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::study"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::UseCaseBody::trial"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::VerificationBody"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::VerificationBody::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::VerificationBody::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::analysisUsage"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::analysisUsage::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::analysisUsage::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::calcUsage"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::calcUsage::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::calcUsage::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::calcUsage::y"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::caseUsage"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::caseUsage::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::caseUsage::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::cases"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::target"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::useCase"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::useCase::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::useCase::step"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::verificationUsage"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::verificationUsage::"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CaseFlows::verificationUsage::step"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Actions::Action"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Actions::Action::done"
    },
    {
      "document": 1,
      "kind": "qualified-name",
      "qualifiedName": "Actions::Action::start"
    },
    {
      "document": 2,
      "kind": "qualified-name",
      "qualifiedName": "Occurrences::Occurrence::endShot"
    },
    {
      "document": 2,
      "kind": "qualified-name",
      "qualifiedName": "Occurrences::Occurrence::startShot"
    },
    {
      "document": 3,
      "kind": "qualified-name",
      "qualifiedName": "UseCases::UseCase"
    },
    {
      "document": 3,
      "kind": "qualified-name",
      "qualifiedName": "UseCases::UseCase::done"
    },
    {
      "document": 3,
      "kind": "qualified-name",
      "qualifiedName": "UseCases::UseCase::start"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::ActionBody",
      "source": 80,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::ActionBody",
      "source": 84,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::AnalysisBody",
      "source": 41,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::AnalysisBody",
      "source": 44,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::CalcBody",
      "source": 66,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::CalcBody",
      "source": 69,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::CaseBody",
      "source": 29,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::CaseBody",
      "source": 32,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::UseCaseBody",
      "source": 1,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::UseCaseBody",
      "source": 18,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "UseCaseUsage",
      "ownerQualifiedName": "CaseFlows::UseCaseBody",
      "source": 4,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::UseCaseBody::nested",
      "source": 7,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::UseCaseBody::nested",
      "source": 10,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::VerificationBody",
      "source": 53,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::VerificationBody",
      "source": 56,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::analysisUsage",
      "source": 47,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::analysisUsage",
      "source": 50,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::calcUsage",
      "source": 73,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::calcUsage",
      "source": 76,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::caseUsage",
      "source": 35,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::caseUsage",
      "source": 38,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::useCase",
      "source": 21,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::useCase",
      "source": 26,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "UseCaseUsage",
      "ownerQualifiedName": "CaseFlows::useCase",
      "source": 24,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::verificationUsage",
      "source": 59,
      "sourceDomain": "workspace"
    },
    {
      "kind": "source-anchor",
      "metaclass": "SuccessionAsUsage",
      "ownerQualifiedName": "CaseFlows::verificationUsage",
      "source": 62,
      "sourceDomain": "workspace"
    },
    {
      "kind": "relationship",
      "ordinal": 61,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 62,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 64,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 66,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 68,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 69,
      "relationshipKind": "containment",
      "source": 0
    },
    {
      "kind": "relationship",
      "ordinal": 186,
      "relationshipKind": "succession",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 198,
      "relationshipKind": "thenTarget",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "succession",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 63,
      "relationshipKind": "succession",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "containment",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "succession",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "thenTarget",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "succession",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 48,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 49,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 52,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 53,
      "relationshipKind": "containment",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 139,
      "relationshipKind": "succession",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 150,
      "relationshipKind": "thenTarget",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 51,
      "relationshipKind": "succession",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 54,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 55,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 59,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 60,
      "relationshipKind": "containment",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 164,
      "relationshipKind": "succession",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 172,
      "relationshipKind": "thenTarget",
      "source": 13
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "succession",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 77,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 79,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 80,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 82,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 85,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 87,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 89,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 98,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 100,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 102,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 104,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 105,
      "relationshipKind": "containment",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 233,
      "relationshipKind": "referenceSubsetting",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 90,
      "relationshipKind": "succession",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 239,
      "relationshipKind": "succession",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 284,
      "relationshipKind": "thenTarget",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 78,
      "relationshipKind": "succession",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 84,
      "relationshipKind": "containment",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 86,
      "relationshipKind": "succession",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 99,
      "relationshipKind": "succession",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 91,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 92,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 93,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 94,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 96,
      "relationshipKind": "containment",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 81,
      "relationshipKind": "succession",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 268,
      "relationshipKind": "succession",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 280,
      "relationshipKind": "thenTarget",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 97,
      "relationshipKind": "succession",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 88,
      "relationshipKind": "succession",
      "source": 24
    },
    {
      "kind": "relationship",
      "ordinal": 103,
      "relationshipKind": "succession",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 83,
      "relationshipKind": "succession",
      "source": 26
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "succession",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 64,
      "relationshipKind": "thenTarget",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "succession",
      "source": 29
    },
    {
      "kind": "relationship",
      "ordinal": 70,
      "relationshipKind": "containment",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 71,
      "relationshipKind": "containment",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 73,
      "relationshipKind": "containment",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "containment",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 76,
      "relationshipKind": "containment",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 212,
      "relationshipKind": "succession",
      "source": 31
    },
    {
      "kind": "relationship",
      "ordinal": 220,
      "relationshipKind": "thenTarget",
      "source": 31
    },
    {
      "kind": "relationship",
      "ordinal": 74,
      "relationshipKind": "succession",
      "source": 32
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "containment",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 68,
      "relationshipKind": "succession",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 78,
      "relationshipKind": "thenTarget",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "succession",
      "source": 35
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 37
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "containment",
      "source": 37
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "containment",
      "source": 37
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "containment",
      "source": 37
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 37
    },
    {
      "kind": "relationship",
      "ordinal": 92,
      "relationshipKind": "succession",
      "source": 38
    },
    {
      "kind": "relationship",
      "ordinal": 100,
      "relationshipKind": "thenTarget",
      "source": 38
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "succession",
      "source": 39
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "containment",
      "source": 42
    },
    {
      "kind": "relationship",
      "ordinal": 113,
      "relationshipKind": "referenceSubsetting",
      "source": 43
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "succession",
      "source": 43
    },
    {
      "kind": "relationship",
      "ordinal": 119,
      "relationshipKind": "succession",
      "source": 43
    },
    {
      "kind": "relationship",
      "ordinal": 127,
      "relationshipKind": "thenTarget",
      "source": 43
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "succession",
      "source": 44
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "containment",
      "source": 45
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "containment",
      "source": 45
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "containment",
      "source": 45
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "containment",
      "source": 45
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 45
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "succession",
      "source": 46
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "thenTarget",
      "source": 46
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "succession",
      "source": 47
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 53,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 81,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 103,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 153,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 175,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 201,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 223,
      "relationshipKind": "redefinition",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 52,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 80,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 102,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 152,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 174,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 200,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 222,
      "relationshipKind": "typing",
      "source": 49
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 58,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 86,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 108,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 158,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 180,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 206,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 228,
      "relationshipKind": "redefinition",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 47,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 56,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 65,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 72,
      "relationshipKind": "succession",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 57,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 85,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 107,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 157,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 179,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 205,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 227,
      "relationshipKind": "typing",
      "source": 50
    },
    {
      "kind": "relationship",
      "ordinal": 130,
      "relationshipKind": "redefinition",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 264,
      "relationshipKind": "redefinition",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 295,
      "relationshipKind": "redefinition",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 129,
      "relationshipKind": "typing",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 263,
      "relationshipKind": "typing",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 294,
      "relationshipKind": "typing",
      "source": 54
    },
    {
      "kind": "relationship",
      "ordinal": 134,
      "relationshipKind": "redefinition",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 271,
      "relationshipKind": "redefinition",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 299,
      "relationshipKind": "redefinition",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "succession",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 95,
      "relationshipKind": "succession",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 101,
      "relationshipKind": "succession",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 133,
      "relationshipKind": "typing",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 270,
      "relationshipKind": "typing",
      "source": 55
    },
    {
      "kind": "relationship",
      "ordinal": 298,
      "relationshipKind": "typing",
      "source": 55
    }
  ],
  "selectedView": {
    "reference": 40,
    "kind": "action-flow-view",
    "name": "cases",
    "source": 86
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 43,
        "origin": 10,
        "provenance": "authored",
        "reference": 92,
        "source": 7,
        "target": 10
      },
      {
        "kind": "succession",
        "navigation": 43,
        "origin": 10,
        "provenance": "authored",
        "reference": 229,
        "source": 12,
        "target": 10
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 8,
        "provenance": "authored",
        "reference": 93,
        "source": 7,
        "target": 8
      },
      {
        "kind": "containment",
        "navigation": 44,
        "origin": 9,
        "provenance": "authored",
        "reference": 94,
        "source": 7,
        "target": 9
      },
      {
        "kind": "succession",
        "navigation": 44,
        "origin": 9,
        "provenance": "authored",
        "reference": 99,
        "source": 10,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 11,
        "provenance": "implied",
        "reference": 95,
        "source": 7,
        "target": 11
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 12,
        "provenance": "implied",
        "reference": 96,
        "source": 7,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 59,
        "origin": 33,
        "provenance": "authored",
        "reference": 194,
        "source": 32,
        "target": 33
      },
      {
        "kind": "containment",
        "navigation": 61,
        "origin": 35,
        "provenance": "authored",
        "reference": 195,
        "source": 32,
        "target": 35
      },
      {
        "kind": "succession",
        "navigation": 61,
        "origin": 35,
        "provenance": "authored",
        "reference": 230,
        "source": 37,
        "target": 35
      },
      {
        "kind": "containment",
        "navigation": 62,
        "origin": 34,
        "provenance": "authored",
        "reference": 196,
        "source": 32,
        "target": 34
      },
      {
        "kind": "succession",
        "navigation": 62,
        "origin": 34,
        "provenance": "authored",
        "reference": 201,
        "source": 35,
        "target": 36
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 36,
        "provenance": "implied",
        "reference": 197,
        "source": 32,
        "target": 36
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 37,
        "provenance": "implied",
        "reference": 198,
        "source": 32,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 53,
        "origin": 39,
        "provenance": "authored",
        "reference": 150,
        "source": 38,
        "target": 39
      },
      {
        "kind": "containment",
        "navigation": 55,
        "origin": 41,
        "provenance": "authored",
        "reference": 151,
        "source": 38,
        "target": 41
      },
      {
        "kind": "succession",
        "navigation": 55,
        "origin": 41,
        "provenance": "authored",
        "reference": 231,
        "source": 43,
        "target": 41
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 42,
        "provenance": "implied",
        "reference": 152,
        "source": 38,
        "target": 42
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 43,
        "provenance": "implied",
        "reference": 153,
        "source": 38,
        "target": 43
      },
      {
        "kind": "containment",
        "navigation": 56,
        "origin": 40,
        "provenance": "authored",
        "reference": 154,
        "source": 38,
        "target": 40
      },
      {
        "kind": "succession",
        "navigation": 56,
        "origin": 40,
        "provenance": "authored",
        "reference": 157,
        "source": 41,
        "target": 42
      },
      {
        "kind": "containment",
        "navigation": 73,
        "origin": 45,
        "provenance": "authored",
        "reference": 166,
        "source": 44,
        "target": 45
      },
      {
        "kind": "containment",
        "navigation": 75,
        "origin": 47,
        "provenance": "authored",
        "reference": 167,
        "source": 44,
        "target": 47
      },
      {
        "kind": "succession",
        "navigation": 75,
        "origin": 47,
        "provenance": "authored",
        "reference": 232,
        "source": 50,
        "target": 47
      },
      {
        "kind": "containment",
        "navigation": 78,
        "origin": 48,
        "provenance": "authored",
        "reference": 168,
        "source": 44,
        "target": 48
      },
      {
        "kind": "containment",
        "navigation": 76,
        "origin": 46,
        "provenance": "authored",
        "reference": 169,
        "source": 44,
        "target": 46
      },
      {
        "kind": "succession",
        "navigation": 76,
        "origin": 46,
        "provenance": "authored",
        "reference": 174,
        "source": 47,
        "target": 49
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 49,
        "provenance": "implied",
        "reference": 170,
        "source": 44,
        "target": 49
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 50,
        "provenance": "implied",
        "reference": 171,
        "source": 44,
        "target": 50
      },
      {
        "kind": "containment",
        "navigation": 35,
        "origin": 52,
        "provenance": "authored",
        "reference": 175,
        "source": 51,
        "target": 52
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 54,
        "provenance": "authored",
        "reference": 176,
        "source": 51,
        "target": 54
      },
      {
        "kind": "succession",
        "navigation": 37,
        "origin": 54,
        "provenance": "authored",
        "reference": 233,
        "source": 56,
        "target": 54
      },
      {
        "kind": "containment",
        "navigation": 38,
        "origin": 53,
        "provenance": "authored",
        "reference": 177,
        "source": 51,
        "target": 53
      },
      {
        "kind": "succession",
        "navigation": 38,
        "origin": 53,
        "provenance": "authored",
        "reference": 182,
        "source": 54,
        "target": 55
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 55,
        "provenance": "implied",
        "reference": 178,
        "source": 51,
        "target": 55
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 56,
        "provenance": "implied",
        "reference": 179,
        "source": 51,
        "target": 56
      },
      {
        "kind": "containment",
        "navigation": 24,
        "origin": 80,
        "provenance": "authored",
        "reference": 183,
        "source": 77,
        "target": 80
      },
      {
        "kind": "succession",
        "navigation": 24,
        "origin": 80,
        "provenance": "authored",
        "reference": 193,
        "source": 81,
        "target": 80
      },
      {
        "kind": "containment",
        "navigation": 21,
        "origin": 78,
        "provenance": "authored",
        "reference": 184,
        "source": 77,
        "target": 78
      },
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 81,
        "provenance": "authored",
        "reference": 185,
        "source": 77,
        "target": 81
      },
      {
        "kind": "succession",
        "navigation": 23,
        "origin": 81,
        "provenance": "authored",
        "reference": 256,
        "source": 83,
        "target": 81
      },
      {
        "kind": "containment",
        "navigation": 26,
        "origin": 79,
        "provenance": "authored",
        "reference": 186,
        "source": 77,
        "target": 79
      },
      {
        "kind": "succession",
        "navigation": 26,
        "origin": 79,
        "provenance": "authored",
        "reference": 190,
        "source": 80,
        "target": 82
      },
      {
        "kind": "containment",
        "navigation": 96,
        "origin": 82,
        "provenance": "implied",
        "reference": 187,
        "source": 77,
        "target": 82
      },
      {
        "kind": "containment",
        "navigation": 93,
        "origin": 83,
        "provenance": "implied",
        "reference": 188,
        "source": 77,
        "target": 83
      },
      {
        "kind": "containment",
        "navigation": 66,
        "origin": 64,
        "provenance": "authored",
        "reference": 100,
        "source": 63,
        "target": 64
      },
      {
        "kind": "containment",
        "navigation": 68,
        "origin": 66,
        "provenance": "authored",
        "reference": 101,
        "source": 63,
        "target": 66
      },
      {
        "kind": "succession",
        "navigation": 68,
        "origin": 66,
        "provenance": "authored",
        "reference": 234,
        "source": 70,
        "target": 66
      },
      {
        "kind": "containment",
        "navigation": 65,
        "origin": 67,
        "provenance": "authored",
        "reference": 102,
        "source": 63,
        "target": 67
      },
      {
        "kind": "containment",
        "navigation": 71,
        "origin": 68,
        "provenance": "authored",
        "reference": 103,
        "source": 63,
        "target": 68
      },
      {
        "kind": "containment",
        "navigation": 69,
        "origin": 65,
        "provenance": "authored",
        "reference": 104,
        "source": 63,
        "target": 65
      },
      {
        "kind": "succession",
        "navigation": 69,
        "origin": 65,
        "provenance": "authored",
        "reference": 109,
        "source": 66,
        "target": 69
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 69,
        "provenance": "implied",
        "reference": 105,
        "source": 63,
        "target": 69
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 70,
        "provenance": "implied",
        "reference": 106,
        "source": 63,
        "target": 70
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 72,
        "provenance": "authored",
        "reference": 110,
        "source": 71,
        "target": 72
      },
      {
        "kind": "containment",
        "navigation": 31,
        "origin": 74,
        "provenance": "authored",
        "reference": 111,
        "source": 71,
        "target": 74
      },
      {
        "kind": "succession",
        "navigation": 31,
        "origin": 74,
        "provenance": "authored",
        "reference": 235,
        "source": 76,
        "target": 74
      },
      {
        "kind": "containment",
        "navigation": 32,
        "origin": 73,
        "provenance": "authored",
        "reference": 112,
        "source": 71,
        "target": 73
      },
      {
        "kind": "succession",
        "navigation": 32,
        "origin": 73,
        "provenance": "authored",
        "reference": 117,
        "source": 74,
        "target": 75
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 75,
        "provenance": "implied",
        "reference": 113,
        "source": 71,
        "target": 75
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 76,
        "provenance": "implied",
        "reference": 114,
        "source": 71,
        "target": 76
      },
      {
        "kind": "containment",
        "navigation": 80,
        "origin": 1,
        "provenance": "authored",
        "reference": 82,
        "source": 0,
        "target": 1
      },
      {
        "kind": "containment",
        "navigation": 83,
        "origin": 3,
        "provenance": "authored",
        "reference": 83,
        "source": 0,
        "target": 3
      },
      {
        "kind": "succession",
        "navigation": 83,
        "origin": 3,
        "provenance": "authored",
        "reference": 91,
        "source": 4,
        "target": 3
      },
      {
        "kind": "containment",
        "navigation": 82,
        "origin": 4,
        "provenance": "authored",
        "reference": 84,
        "source": 0,
        "target": 4
      },
      {
        "kind": "succession",
        "navigation": 82,
        "origin": 4,
        "provenance": "authored",
        "reference": 236,
        "source": 6,
        "target": 4
      },
      {
        "kind": "containment",
        "navigation": 84,
        "origin": 2,
        "provenance": "authored",
        "reference": 85,
        "source": 0,
        "target": 2
      },
      {
        "kind": "succession",
        "navigation": 84,
        "origin": 2,
        "provenance": "authored",
        "reference": 90,
        "source": 3,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 5,
        "provenance": "implied",
        "reference": 86,
        "source": 0,
        "target": 5
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 6,
        "provenance": "implied",
        "reference": 87,
        "source": 0,
        "target": 6
      },
      {
        "kind": "containment",
        "navigation": 47,
        "origin": 58,
        "provenance": "authored",
        "reference": 158,
        "source": 57,
        "target": 58
      },
      {
        "kind": "containment",
        "navigation": 49,
        "origin": 60,
        "provenance": "authored",
        "reference": 159,
        "source": 57,
        "target": 60
      },
      {
        "kind": "succession",
        "navigation": 49,
        "origin": 60,
        "provenance": "authored",
        "reference": 237,
        "source": 62,
        "target": 60
      },
      {
        "kind": "containment",
        "navigation": 50,
        "origin": 59,
        "provenance": "authored",
        "reference": 160,
        "source": 57,
        "target": 59
      },
      {
        "kind": "succession",
        "navigation": 50,
        "origin": 59,
        "provenance": "authored",
        "reference": 165,
        "source": 60,
        "target": 61
      },
      {
        "kind": "containment",
        "navigation": 90,
        "origin": 61,
        "provenance": "implied",
        "reference": 161,
        "source": 57,
        "target": 61
      },
      {
        "kind": "containment",
        "navigation": 87,
        "origin": 62,
        "provenance": "implied",
        "reference": 162,
        "source": 57,
        "target": 62
      },
      {
        "kind": "containment",
        "navigation": 4,
        "origin": 22,
        "provenance": "authored",
        "reference": 118,
        "source": 13,
        "target": 22
      },
      {
        "kind": "succession",
        "navigation": 4,
        "origin": 22,
        "provenance": "authored",
        "reference": 134,
        "source": 29,
        "target": 22
      },
      {
        "kind": "containment",
        "navigation": 1,
        "origin": 14,
        "provenance": "authored",
        "reference": 119,
        "source": 13,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 12,
        "origin": 19,
        "provenance": "authored",
        "reference": 120,
        "source": 13,
        "target": 19
      },
      {
        "kind": "succession",
        "navigation": 12,
        "origin": 19,
        "provenance": "authored",
        "reference": 143,
        "source": 23,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 15,
        "origin": 17,
        "provenance": "authored",
        "reference": 121,
        "source": 13,
        "target": 17
      },
      {
        "kind": "succession",
        "navigation": 15,
        "origin": 17,
        "provenance": "authored",
        "reference": 149,
        "source": 15,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 16,
        "origin": 18,
        "provenance": "authored",
        "reference": 135,
        "source": 17,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 17,
        "origin": 20,
        "provenance": "authored",
        "reference": 122,
        "source": 13,
        "target": 20
      },
      {
        "kind": "succession",
        "navigation": 17,
        "origin": 20,
        "provenance": "authored",
        "reference": 136,
        "source": 17,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 13,
        "origin": 21,
        "provenance": "authored",
        "reference": 123,
        "source": 13,
        "target": 21
      },
      {
        "kind": "succession",
        "navigation": 13,
        "origin": 21,
        "provenance": "authored",
        "reference": 147,
        "source": 19,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 6,
        "origin": 23,
        "provenance": "authored",
        "reference": 124,
        "source": 13,
        "target": 23
      },
      {
        "kind": "succession",
        "navigation": 6,
        "origin": 23,
        "provenance": "authored",
        "reference": 131,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 96,
        "origin": 27,
        "provenance": "implied",
        "reference": 138,
        "source": 23,
        "target": 27
      },
      {
        "kind": "containment",
        "navigation": 7,
        "origin": 24,
        "provenance": "authored",
        "reference": 139,
        "source": 23,
        "target": 24
      },
      {
        "kind": "containment",
        "navigation": 93,
        "origin": 28,
        "provenance": "implied",
        "reference": 140,
        "source": 23,
        "target": 28
      },
      {
        "kind": "containment",
        "navigation": 9,
        "origin": 26,
        "provenance": "authored",
        "reference": 141,
        "source": 23,
        "target": 26
      },
      {
        "kind": "succession",
        "navigation": 9,
        "origin": 26,
        "provenance": "authored",
        "reference": 257,
        "source": 28,
        "target": 26
      },
      {
        "kind": "containment",
        "navigation": 10,
        "origin": 25,
        "provenance": "authored",
        "reference": 142,
        "source": 23,
        "target": 25
      },
      {
        "kind": "succession",
        "navigation": 10,
        "origin": 25,
        "provenance": "authored",
        "reference": 146,
        "source": 26,
        "target": 27
      },
      {
        "kind": "containment",
        "navigation": 18,
        "origin": 16,
        "provenance": "authored",
        "reference": 125,
        "source": 13,
        "target": 16
      },
      {
        "kind": "succession",
        "navigation": 18,
        "origin": 16,
        "provenance": "authored",
        "reference": 137,
        "source": 20,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 3,
        "origin": 29,
        "provenance": "authored",
        "reference": 126,
        "source": 13,
        "target": 29
      },
      {
        "kind": "succession",
        "navigation": 3,
        "origin": 29,
        "provenance": "authored",
        "reference": 258,
        "source": 31,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 14,
        "origin": 15,
        "provenance": "authored",
        "reference": 127,
        "source": 13,
        "target": 15
      },
      {
        "kind": "succession",
        "navigation": 14,
        "origin": 15,
        "provenance": "authored",
        "reference": 148,
        "source": 21,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 96,
        "origin": 30,
        "provenance": "implied",
        "reference": 128,
        "source": 13,
        "target": 30
      },
      {
        "kind": "containment",
        "navigation": 93,
        "origin": 31,
        "provenance": "implied",
        "reference": 129,
        "source": 13,
        "target": 31
      }
    ],
    "exposedRoots": [
      0,
      7,
      13,
      32,
      38,
      44,
      51,
      57,
      63,
      71,
      77
    ],
    "kind": "action-flow-view",
    "metadata": {
      "actions": [
        0,
        3,
        4,
        5,
        6,
        7,
        10,
        11,
        12,
        13,
        15,
        17,
        19,
        20,
        21,
        22,
        23,
        26,
        27,
        28,
        29,
        30,
        31,
        32,
        35,
        36,
        37,
        38,
        41,
        42,
        43,
        44,
        47,
        49,
        50,
        51,
        54,
        55,
        56,
        57,
        60,
        61,
        62,
        63,
        66,
        69,
        70,
        71,
        74,
        75,
        76,
        77,
        80,
        81,
        82,
        83
      ],
      "controlNodes": []
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              6,
              5
            ],
            "provenance": "inherited"
          },
          {
            "kind": "calculations",
            "members": [
              3
            ],
            "provenance": "direct"
          },
          {
            "kind": "use-cases",
            "members": [
              4
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionDefinition",
        "multiplicity": null,
        "name": "ActionBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:4a777390c82f329d5a2c0b9f929c747bfc89a5664edf908321494b6e236dc087",
        "reference": 0,
        "source": 79,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:54d2796eecf9da392d089e2931e34b8a23ba065753c741d3f181b1a12e4055f4",
        "reference": 56,
        "source": 80,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 0,
        "presentationKey": "p:8de356523335c34e0d0a4c951d7940e6f64876ba8beba82c3caeaa83ce31e7bb",
        "reference": 57,
        "source": 84,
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
        "metaclass": "CalculationUsage",
        "multiplicity": null,
        "name": "figure",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:00ffcf670b5170ca233fcc11f6c545787e755628ec5f6d5e06ea3d413e347e85",
        "reference": 2,
        "source": 83,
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:69fda98a8ced56f95bb5ed524f0a05a874a8f533af78f913299b9b57488c7025",
        "reference": 3,
        "source": 82,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:6b8055866fe74bc9071ec2439a3f0021ce2304e90ab84f96619d75a4085629cd",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d6b75b166b4f887865cb9b80a6dc58acb11e8b16c19ca9cc13bf22d679780d96",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              12,
              11
            ],
            "provenance": "inherited"
          },
          {
            "kind": "calculations",
            "members": [
              10
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AnalysisCaseDefinition",
        "multiplicity": null,
        "name": "AnalysisBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:276b535d855b25f3050d55413e5511fcea48d5f25e85f4dee1f708cf5cba6df9",
        "reference": 4,
        "source": 40,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 7,
        "presentationKey": "p:4e75c4655f63ded39cc61d08a3b4ff05c759fb1de6c9083984967c67f754c1d2",
        "reference": 58,
        "source": 41,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 7,
        "presentationKey": "p:5d34e342bbe42a5c00513bf010dd10072d08ae59994e29df49a1e99a3c42cb02",
        "reference": 59,
        "source": 44,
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
        "metaclass": "CalculationUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 7,
        "presentationKey": "p:f9bbc0ca9b0aa4d0d5bfa4a6d0eb6e46550d689429e7c2fad39933e6a38f796b",
        "reference": 6,
        "source": 43,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 7,
        "presentationKey": "p:d6c56c71be9a8334cdebe769eb2a4081a6612069e4f8275aa617f57f4699a814",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 7,
        "presentationKey": "p:1bf8f0c7a43b3e01dd330e60a64be4a795f06d7815a110953208310611e2f348",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              20
            ],
            "provenance": "direct"
          },
          {
            "kind": "calculations",
            "members": [
              17
            ],
            "provenance": "direct"
          },
          {
            "kind": "cases",
            "members": [
              19
            ],
            "provenance": "direct"
          },
          {
            "kind": "use-cases",
            "members": [
              29,
              22,
              23
            ],
            "provenance": "direct"
          },
          {
            "kind": "use-cases",
            "members": [
              31,
              30
            ],
            "provenance": "inherited"
          },
          {
            "kind": "analyses",
            "members": [
              21
            ],
            "provenance": "direct"
          },
          {
            "kind": "verifications",
            "members": [
              15
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseDefinition",
        "multiplicity": null,
        "name": "UseCaseBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:a4c1c6fc9b2a80bc87b1cf276e55dfa2ebe3d88a7e30113cb7a6b7995ea5fb52",
        "reference": 15,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 13,
        "presentationKey": "p:5f1fd41a262183c19f8c30b1054501d43ab66930bbbc6b79327cfc532bec409a",
        "reference": 64,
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
        "metaclass": "VerificationCaseUsage",
        "multiplicity": null,
        "name": "trial",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:52ccfbd65f5086060ae691bcbdf83c7253871f4618c5da7eaafc1429633e7bec",
        "reference": 26,
        "source": 14,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 13,
        "presentationKey": "p:b992fd716c8cf245375177ae0e3e1781a69607c2d16da756807bbd512bbbf8fa",
        "reference": 65,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              18
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "CalculationUsage",
        "multiplicity": null,
        "name": "figure",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:7e4f2915b02dfb1c082c85a12dd0a066af2500baad1afadb3a6a7cbe5c01594b",
        "reference": 18,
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
        "direction": "out",
        "featureDirection": "out",
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "result",
        "notationRole": "reference-usage",
        "owner": 17,
        "presentationKey": "p:2b5fa707438198e26eac89fb1ad8d73f63134855cef19eb84aa12cea1d9d8291",
        "reference": 19,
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
        "metaclass": "CaseUsage",
        "multiplicity": null,
        "name": "plain",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:727430a5a06a2266b9fc11c03eae9d5a6db0dad60a156f00f52aa073e34db637",
        "reference": 24,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "last",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:0de0b8c9195fdd2e988c2de08ad8410bd6a00efa5c6534545ca2e5a59448220e",
        "reference": 20,
        "source": 17,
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
        "metaclass": "AnalysisCaseUsage",
        "multiplicity": null,
        "name": "study",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:c2f0a00955f3beb61bf7d0501c0eddc8832b1728c68aa02e8a23f73a3ed48623",
        "reference": 25,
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
        "declarationPrefix": [
          "include"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "target",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:11ed72a5b4af0f63c0ed59427deea03916dd4c43665374bbfc92faa558fdd78a",
        "reference": 66,
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              26
            ],
            "provenance": "direct"
          },
          {
            "kind": "use-cases",
            "members": [
              28,
              27
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "nested",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:dd72beade160117af177556ac2a4d86bfe7c08f1eb6f6f55265c088de2308e46",
        "reference": 21,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 23,
        "presentationKey": "p:f89c69bba9e096aad8b1d32a716017711a8b2d6fb3f13e438c52f590f8c447e8",
        "reference": 67,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 23,
        "presentationKey": "p:2b0537689629556a8a2165afea0eb9fabf1f305f3bd91cb06320c0b722f513b2",
        "reference": 68,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "inner",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:6649f7d2fab875d19ec5cd463ee3cd1fa5f1cc55be13361eaca987b879af90fc",
        "reference": 23,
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
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:3d4fb4367a954469b878a97a9dd14d3d6b8899b76fa98c79a86ce57e1a568ce7",
        "reference": 54,
        "source": 96,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 23,
        "presentationKey": "p:77c989b4d6aa954848d153adf24ef1255064e4b3ff601f726fc8faf3b5bcfc61",
        "reference": 55,
        "source": 93,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "include"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "declared",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:f6ee0ce0f4207c6fb8b62dea47714d03af70bf7076b0013d5f87c0b860d56427",
        "reference": 17,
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
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:c8ecc887959407cb5f62136bebd613b578be5a0fe4d935fdb3395f97443fe536",
        "reference": 54,
        "source": 96,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 13,
        "presentationKey": "p:93ffe2027f23dcc1817bd56d1bf62d50fa30fa23c8d4184e5ce09e30eccdeffe",
        "reference": 55,
        "source": 93,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              35
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              37,
              36
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "VerificationCaseUsage",
        "multiplicity": null,
        "name": "verificationUsage",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:bb8055025f0e71ee66a84b1d02b65cbf6c8e8de5393701dac2def6f23842f09c",
        "reference": 45,
        "source": 58,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 32,
        "presentationKey": "p:918ab8cc280f90e5d911381387f454d041300cc163b2972cf8d34b0a3af8f150",
        "reference": 80,
        "source": 59,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 32,
        "presentationKey": "p:6b82a62c67b9b14d5ec5bf65e4065a6e957726fbde5db1f7b6a1ddf9e83f62df",
        "reference": 81,
        "source": 62,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 32,
        "presentationKey": "p:84f5077f9556bf8267293d5d2056718018ba46023bd94fd9071b0108efe23eff",
        "reference": 47,
        "source": 61,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 32,
        "presentationKey": "p:22e88df4b6c8fad91b1436dad8dee6a590e19b6d32ad920f3ac1a1a8ba1c0e51",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 32,
        "presentationKey": "p:cad96d8b04161577ec2beca75aeaa0249e1c0300122343ae47c255f477205ffe",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              41
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              43,
              42
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "VerificationCaseDefinition",
        "multiplicity": null,
        "name": "VerificationBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:03152c53c60c56c9ae8c95f6f431b4d4503ccd6fb19eea487a522fc4cecd0a82",
        "reference": 27,
        "source": 52,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 38,
        "presentationKey": "p:f35327af136becbfad6ff9ec99bea9871a7567a4df8e70f67fa9173b28c9060c",
        "reference": 69,
        "source": 53,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 38,
        "presentationKey": "p:5ec73cdeecdbd218eaf44e07721c62eed928002cf34cec9ea669fee1fd30ecf2",
        "reference": 70,
        "source": 56,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 38,
        "presentationKey": "p:d1c80070a8520c73b50ef795b2da6332c77efbeafc5a23c973f5f5e6dbd0afda",
        "reference": 29,
        "source": 55,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 38,
        "presentationKey": "p:140bb7893523c62bb050b25abc48792e2c1c5285afa565b375cf27016578046f",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 38,
        "presentationKey": "p:43d18438f18a1f8f0cba3d30ea8316ebe5d0e11bb394bd05550ed4c452044a5f",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              48
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              47
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              50,
              49
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "CalculationUsage",
        "multiplicity": null,
        "name": "calcUsage",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:d8dc4a08e33fac9543142413926370d3e27b5e568d0ec55c8c66eae4cc168073",
        "reference": 33,
        "source": 72,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 44,
        "presentationKey": "p:c6113ee9a5e17e6d8e772db9846f180537124bdd7233c9bb615ac771f90b4966",
        "reference": 73,
        "source": 73,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 44,
        "presentationKey": "p:419367f92539c7dbf9951554af5f1f7c8b176f11c05787e872fbe6690fb128af",
        "reference": 74,
        "source": 76,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 44,
        "presentationKey": "p:14f80da577f169e4692e494d5e7edbf98e75f692e836754a17acb5ebdc5f2da6",
        "reference": 35,
        "source": 75,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": "out",
        "featureDirection": "out",
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "y",
        "notationRole": "reference-usage",
        "owner": 44,
        "presentationKey": "p:732e1ccb7b460c90fb858ed9331a215c2fc19bd769c8e01a086bf9a80978ec18",
        "reference": 36,
        "source": 78,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 44,
        "presentationKey": "p:cccaa5a522c15f34f563b660fa29d32dd181a5a2a0f7a301fdcc0deee583a2e5",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 44,
        "presentationKey": "p:bb8d79142d16cbb29fbd803af08dfdc8b55b22d841dbbde33e17e1a6fb334bde",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              54
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              56,
              55
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "CaseUsage",
        "multiplicity": null,
        "name": "caseUsage",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:0ff888b0e5e4117439a9640bae776e986ec57adf64e3a3dfb0ec03757845090c",
        "reference": 37,
        "source": 34,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 51,
        "presentationKey": "p:62110067b4dd5b95fb07663f4e695adddb2d02266e8b0a93381958154fa03978",
        "reference": 75,
        "source": 35,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 51,
        "presentationKey": "p:061d40980b6c9e805164fa00d9ca601704fc67cc2ea87789dff41aeabd683de1",
        "reference": 76,
        "source": 38,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 51,
        "presentationKey": "p:298d7063d85738c81547413e7926a3aedb41f8a1ff6a7bc2e31e5675432aeb0e",
        "reference": 39,
        "source": 37,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 51,
        "presentationKey": "p:1f775d65bd84d334be8b2e338a56f6c88467eefd0908be9bd38eeadb02eabeb7",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 51,
        "presentationKey": "p:573e2cc97901c57e5fa0d7028a4285373edeb7ee60f0f2441d94a5850bc3a653",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              60
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              62,
              61
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "AnalysisCaseUsage",
        "multiplicity": null,
        "name": "analysisUsage",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:1d0a06f39bb898a42549cc4591ac62d47d1820680434af7a35ba0f4ae2bf71c6",
        "reference": 30,
        "source": 46,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 57,
        "presentationKey": "p:cec98fded7b7e34b3d6a11aa5aa7f916906f848f0add528100b8a391ca3e5896",
        "reference": 71,
        "source": 47,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 57,
        "presentationKey": "p:ccbcc7daf1f0c76c0b1047bed118130bf9547add4faae1538d216ef3b04a1086",
        "reference": 72,
        "source": 50,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 57,
        "presentationKey": "p:56e65ea64721011c3072cd2d265ecaa28ae80f2a58070992361959583bcb8562",
        "reference": 32,
        "source": 49,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 57,
        "presentationKey": "p:779b38541b10826c381e3d5de35c2dcd3c6cd33e496c245de9cb09cd435abf3f",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 57,
        "presentationKey": "p:9e27df575cfcc4fe8d16cf28bbc394a1137108901babe88cb4c6114a137e5549",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "attributes",
            "members": [
              67,
              68
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              66
            ],
            "provenance": "direct"
          },
          {
            "kind": "actions",
            "members": [
              70,
              69
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "CalculationDefinition",
        "multiplicity": null,
        "name": "CalcBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:8745bbabd87729bd83ea35a1fcb446d1b60ec3774e62eb73eafe498deba713e7",
        "reference": 7,
        "source": 64,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 63,
        "presentationKey": "p:2dff8fc2823f0bc55c4d9c03c201ebb0aa513480f457c85937329db06ae6803a",
        "reference": 60,
        "source": 66,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 63,
        "presentationKey": "p:f7c2735122d969d94bb7dd4a53f6b596ff89907f1d6c51da727cb75c8205fa85",
        "reference": 61,
        "source": 69,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 63,
        "presentationKey": "p:e495371bb3ceb659b7d228de305966584028185dd9ffecb119c49d41f776dfc3",
        "reference": 9,
        "source": 68,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": "in",
        "featureDirection": "in",
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "x",
        "notationRole": "reference-usage",
        "owner": 63,
        "presentationKey": "p:bbfd4f3ae23447ecc11bbb580243bddd590063f5e0a50bfcf6940a62be96b166",
        "reference": 10,
        "source": 65,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": "out",
        "featureDirection": "out",
        "metaclass": "ReferenceUsage",
        "multiplicity": null,
        "name": "y",
        "notationRole": "reference-usage",
        "owner": 63,
        "presentationKey": "p:a1b037d22d9c30d02cbf1302d211e2f5ac5871f96fc8eb5d8c8eecb17eb867b9",
        "reference": 11,
        "source": 71,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 63,
        "presentationKey": "p:3e1a6d943f2919a7cc6fd00a534b22068bfa67395d43493fb7a4b55e72134502",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 63,
        "presentationKey": "p:995bdfbc80bd9ec9e17b5448bb6b5181d78170851aa3be99fcbf74c9b934ec45",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "actions",
            "members": [
              76,
              75
            ],
            "provenance": "inherited"
          },
          {
            "kind": "use-cases",
            "members": [
              74
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "CaseDefinition",
        "multiplicity": null,
        "name": "CaseBody",
        "notationRole": "definition",
        "owner": null,
        "presentationKey": "p:b6c2c9e32bd90ed3401a551fcfb88bf0e552838661d9561338848f344203bfa6",
        "reference": 12,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 71,
        "presentationKey": "p:84c1c283bd6fe7a22c26c6372ba37b337dbf53b6f2f614821bd2d3b6077ccc2d",
        "reference": 62,
        "source": 29,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 71,
        "presentationKey": "p:52b265ff57860c03406f8a6c39000567de523f92a0923f73579b6794ae9277b8",
        "reference": 63,
        "source": 32,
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 71,
        "presentationKey": "p:fa4aabef7a9495b85296bb07c5fd7bdf024ed6075e0e2cb6c3360f091279eda8",
        "reference": 14,
        "source": 31,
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
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 71,
        "presentationKey": "p:9b36bdccd6da9536ee3ab20b20e464a8dc10890d7868b29e40c2511d275b1eec",
        "reference": 49,
        "source": 90,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "ActionUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 71,
        "presentationKey": "p:5cf5c2915e42d71718128c9e02a5114394379bb9bf86b18955e3079268195f3b",
        "reference": 50,
        "source": 87,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Action",
              "reference": 48
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "use-cases",
            "members": [
              81,
              80
            ],
            "provenance": "direct"
          },
          {
            "kind": "use-cases",
            "members": [
              83,
              82
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "useCase",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:96ed567022776ca6812ee46c0d70fca1889d3d0f323806529088151b11377516",
        "reference": 42,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 77,
        "presentationKey": "p:b7fa946b3f5bbf972cd4dbcca08d63f433efa350b1e8838b64359c3fd96ae9b5",
        "reference": 77,
        "source": 21,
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
        "metaclass": "SuccessionAsUsage",
        "multiplicity": null,
        "name": null,
        "notationRole": "unsupported",
        "owner": 77,
        "presentationKey": "p:8af9ee5e1341bdde88f978da5687b491901acade917e881063aa1a71fceea0eb",
        "reference": 78,
        "source": 26,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "include"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "target",
        "nameIsImplied": true,
        "notationRole": "usage",
        "owner": 77,
        "presentationKey": "p:330aef85c1fe79fcdbdc35d828a37eede34c05346bc51b6fff9c447b922a21b4",
        "reference": 79,
        "source": 24,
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
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "step",
        "notationRole": "usage",
        "owner": 77,
        "presentationKey": "p:cc62cef882474eb6270106b6332e64256ac428f36788e879abc58e34cf816a87",
        "reference": 44,
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "done",
        "notationRole": "usage",
        "owner": 77,
        "presentationKey": "p:f436aad0d5351d98d0de573a18e20f1234150f5670ab813e4f2160c004cb391e",
        "reference": 54,
        "source": 96,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "declarationPrefix": [
          "ref"
        ],
        "direction": null,
        "featureDirection": null,
        "metaclass": "UseCaseUsage",
        "multiplicity": null,
        "name": "start",
        "notationRole": "usage",
        "owner": 77,
        "presentationKey": "p:9e336079085ba5a08e22745983dc47f6106ba4b678d8519c52ec46c461fac907",
        "reference": 55,
        "source": 93,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "UseCase",
              "reference": 53
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "succession",
        "navigation": 42,
        "provenance": "authored",
        "reference": 97,
        "source": 8,
        "target": {
          "node": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 45,
        "provenance": "authored",
        "reference": 98,
        "source": 9,
        "target": {
          "node": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 211,
        "source": 11,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 202,
        "source": 11,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 238,
        "source": 12,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 220,
        "source": 12,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 60,
        "provenance": "authored",
        "reference": 199,
        "source": 33,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 63,
        "provenance": "authored",
        "reference": 200,
        "source": 34,
        "target": {
          "node": 36,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 212,
        "source": 36,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 203,
        "source": 36,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 239,
        "source": 37,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 221,
        "source": 37,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 54,
        "provenance": "authored",
        "reference": 155,
        "source": 39,
        "target": {
          "node": 43,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 213,
        "source": 42,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 204,
        "source": 42,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 240,
        "source": 43,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 222,
        "source": 43,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 57,
        "provenance": "authored",
        "reference": 156,
        "source": 40,
        "target": {
          "node": 42,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 74,
        "provenance": "authored",
        "reference": 172,
        "source": 45,
        "target": {
          "node": 50,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 77,
        "provenance": "authored",
        "reference": 173,
        "source": 46,
        "target": {
          "node": 49,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 214,
        "source": 49,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 205,
        "source": 49,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 241,
        "source": 50,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 223,
        "source": 50,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 36,
        "provenance": "authored",
        "reference": 180,
        "source": 52,
        "target": {
          "node": 56,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 39,
        "provenance": "authored",
        "reference": 181,
        "source": 53,
        "target": {
          "node": 55,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 215,
        "source": 55,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 206,
        "source": 55,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 242,
        "source": 56,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 224,
        "source": 56,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 25,
        "provenance": "authored",
        "reference": 189,
        "source": 80,
        "target": {
          "reference": 41,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 22,
        "provenance": "authored",
        "reference": 191,
        "source": 78,
        "target": {
          "node": 83,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 27,
        "provenance": "authored",
        "reference": 192,
        "source": 79,
        "target": {
          "node": 82,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 97,
        "provenance": "authored",
        "reference": 250,
        "source": 82,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 98,
        "provenance": "authored",
        "reference": 247,
        "source": 82,
        "target": {
          "reference": 49,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 94,
        "provenance": "authored",
        "reference": 259,
        "source": 83,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 95,
        "provenance": "authored",
        "reference": 253,
        "source": 83,
        "target": {
          "reference": 50,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 67,
        "provenance": "authored",
        "reference": 107,
        "source": 64,
        "target": {
          "node": 70,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 70,
        "provenance": "authored",
        "reference": 108,
        "source": 65,
        "target": {
          "node": 69,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 216,
        "source": 69,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 207,
        "source": 69,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 243,
        "source": 70,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 225,
        "source": 70,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 30,
        "provenance": "authored",
        "reference": 115,
        "source": 72,
        "target": {
          "node": 76,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 33,
        "provenance": "authored",
        "reference": 116,
        "source": 73,
        "target": {
          "node": 75,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 217,
        "source": 75,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 208,
        "source": 75,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 244,
        "source": 76,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 226,
        "source": 76,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 81,
        "provenance": "authored",
        "reference": 88,
        "source": 1,
        "target": {
          "node": 6,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 85,
        "provenance": "authored",
        "reference": 89,
        "source": 2,
        "target": {
          "node": 5,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 218,
        "source": 5,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 209,
        "source": 5,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 245,
        "source": 6,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 227,
        "source": 6,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 48,
        "provenance": "authored",
        "reference": 163,
        "source": 58,
        "target": {
          "node": 62,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 51,
        "provenance": "authored",
        "reference": 164,
        "source": 59,
        "target": {
          "node": 61,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 91,
        "provenance": "authored",
        "reference": 219,
        "source": 61,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 92,
        "provenance": "authored",
        "reference": 210,
        "source": 61,
        "target": {
          "reference": 51,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 88,
        "provenance": "authored",
        "reference": 246,
        "source": 62,
        "target": {
          "reference": 48,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 89,
        "provenance": "authored",
        "reference": 228,
        "source": 62,
        "target": {
          "reference": 52,
          "status": "resolved"
        }
      },
      {
        "kind": "referenceSubsetting",
        "navigation": 5,
        "provenance": "authored",
        "reference": 130,
        "source": 22,
        "target": {
          "reference": 41,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 2,
        "provenance": "authored",
        "reference": 132,
        "source": 14,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 97,
        "provenance": "authored",
        "reference": 251,
        "source": 27,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 98,
        "provenance": "authored",
        "reference": 248,
        "source": 27,
        "target": {
          "reference": 49,
          "status": "resolved"
        }
      },
      {
        "kind": "succession",
        "navigation": 8,
        "provenance": "authored",
        "reference": 144,
        "source": 24,
        "target": {
          "node": 28,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 94,
        "provenance": "authored",
        "reference": 260,
        "source": 28,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 95,
        "provenance": "authored",
        "reference": 254,
        "source": 28,
        "target": {
          "reference": 50,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 11,
        "provenance": "authored",
        "reference": 145,
        "source": 25,
        "target": {
          "node": 27,
          "status": "resolved"
        }
      },
      {
        "kind": "thenTarget",
        "navigation": 19,
        "provenance": "authored",
        "reference": 133,
        "source": 16,
        "target": {
          "node": 30,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 97,
        "provenance": "authored",
        "reference": 252,
        "source": 30,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 98,
        "provenance": "authored",
        "reference": 249,
        "source": 30,
        "target": {
          "reference": 49,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 94,
        "provenance": "authored",
        "reference": 261,
        "source": 31,
        "target": {
          "reference": 53,
          "status": "resolved"
        }
      },
      {
        "kind": "redefinition",
        "navigation": 95,
        "provenance": "authored",
        "reference": 255,
        "source": 31,
        "target": {
          "reference": 50,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "action-flow"
    }
  }
}

~~~
