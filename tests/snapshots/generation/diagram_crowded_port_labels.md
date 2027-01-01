# META
~~~ini
description=Ten named connectors ending at neighbouring ports on one controller reserve measured port-label boxes and keep crowded connector names in tooltips when no clear label position exists
type=generate
libraries=standard
require_complete_publication=true
require_no_diagnostics=true
plugin=native:diagram
viewKind=interconnection-view
viewDocument=model.sysml
viewQualifiedName=CrowdedPorts::topology
~~~
# SOURCE
## model.sysml
~~~sysml
package CrowdedPorts {
    private import StandardViewDefinitions::*;
    port def Signal { out attribute value : ScalarValues::Boolean; }
    part def Endpoint { port data : Signal; }
    part def Controller {
        port channel01 : ~Signal;
        port channel02 : ~Signal;
        port channel03 : ~Signal;
        port channel04 : ~Signal;
        port channel05 : ~Signal;
        port channel06 : ~Signal;
        port channel07 : ~Signal;
        port channel08 : ~Signal;
        port channel09 : ~Signal;
        port channel10 : ~Signal;
    }
    part network {
        part controller : Controller;
        part endpoint01 : Endpoint;
        part endpoint02 : Endpoint;
        part endpoint03 : Endpoint;
        part endpoint04 : Endpoint;
        part endpoint05 : Endpoint;
        part endpoint06 : Endpoint;
        part endpoint07 : Endpoint;
        part endpoint08 : Endpoint;
        part endpoint09 : Endpoint;
        part endpoint10 : Endpoint;
        connection link01 connect endpoint01.data to controller.channel01;
        connection link02 connect endpoint02.data to controller.channel02;
        connection link03 connect endpoint03.data to controller.channel03;
        connection link04 connect endpoint04.data to controller.channel04;
        connection link05 connect endpoint05.data to controller.channel05;
        connection link06 connect endpoint06.data to controller.channel06;
        connection link07 connect endpoint07.data to controller.channel07;
        connection link08 connect endpoint08.data to controller.channel08;
        connection link09 connect endpoint09.data to controller.channel09;
        connection link10 connect endpoint10.data to controller.channel10;
    }
    view topology : InterconnectionView { expose network; }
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
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:478d58846f5bce07cf6e837b906872cd90b9748b364597d08105a78f9830a4ac") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (namespaceImport (reference "StandardViewDefinitions") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal") (conjugated true)))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (kind port) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Signal")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (kind port-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (kind conjugated-port-def) (membership (kind owning) (visibility default)) (effective-identification (name "~Signal") (short-name absent) (provenance original-port-definition)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (kind attribute) (membership (kind feature) (visibility default)) (facts (direction out)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "ScalarValues::Boolean")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Controller")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Endpoint")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint01::data")) (memberAccessOperand (reference "controller::channel01")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint02::data")) (memberAccessOperand (reference "controller::channel02")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint03::data")) (memberAccessOperand (reference "controller::channel03")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint04::data")) (memberAccessOperand (reference "controller::channel04")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint05::data")) (memberAccessOperand (reference "controller::channel05")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint06::data")) (memberAccessOperand (reference "controller::channel06")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint07::data")) (memberAccessOperand (reference "controller::channel07")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint08::data")) (memberAccessOperand (reference "controller::channel08")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint09::data")) (memberAccessOperand (reference "controller::channel09")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind connection) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (memberAccessOperand (reference "endpoint10::data")) (memberAccessOperand (reference "controller::channel10")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (kind view) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "InterconnectionView")))))
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (kind expose) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (viewExpose (reference "network")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (kind featureTyping) (ordinal 0))
      (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (kind featureTyping) (ordinal 0))
      (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (kind featureTyping) (ordinal 0))
      (authored-target "Controller")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (kind featureTyping) (ordinal 0))
      (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint01::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel01")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint02::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel02")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint03::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel03")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint04::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel04")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint05::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel05")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint06::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel06")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint07::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel07")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint08::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel08")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint09::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel09")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 0))
      (authored-target "endpoint10::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 1))
      (authored-target "controller::channel10")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (kind featureTyping) (ordinal 0))
      (authored-target "InterconnectionView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")))))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0))
      (authored-target "network")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))))
  )
  (relationships
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (conjugated true) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 0)))
    (relationship (kind memberAccessOperand) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 1)))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind viewExpose) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller"))) (provenance implied))
    (relationship (kind typing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (target (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (target (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port"))) (provenance implied))
    (relationship (kind conjugation) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (target (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (target (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (provenance implied))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (source inherited) (from (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::timeEnclosedOccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part::ownedPorts")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::ports")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/ports.md") (qualified-name "Ports::Port")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind port-def) (name "Signal")) (anonymous (kind conjugated-port-def) (ordinal 0)))))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")) (scopes any))
      (subtype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))
      (type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues"))))
      (effective-type (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (source direct))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::DataValue")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::dataValues")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::ScalarValue")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (provenance authored))
      (effective-type (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")) (scopes any))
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
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10")))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (source inherited) (from (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::Connection")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::binaryConnections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/connections.md") (qualified-name "Connections::connections")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::BinaryLinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::LinkObject")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::binaryLinkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::linkObjects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology")))
      (type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (effective-type (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")) (source direct))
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
      (supertype (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::View")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/views.md") (qualified-name "Views::views")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology")))
    )
)
~~~
# CONNECTIONS
~~~sexpr
(connections
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint01::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) "controller::channel01")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint02::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) "controller::channel02")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint03::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) "controller::channel03")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint04::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) "controller::channel04")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint05::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) "controller::channel05")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint06::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) "controller::channel06")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint07::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) "controller::channel07")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint08::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) "controller::channel08")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint09::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) "controller::channel09")))
  (connector (id (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind connection) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) "endpoint10::data")) (end bare (feature-chain (root (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (terminal (resolved (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")))) (path (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller")) (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) "controller::channel10")))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/model.sysml") (range (start 1 19) (end 1 45)) (probe (position 1 19))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "StandardViewDefinitions")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 5 26) (end 5 32)) (probe (position 5 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 6 26) (end 6 32)) (probe (position 6 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 7 26) (end 7 32)) (probe (position 7 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 8 26) (end 8 32)) (probe (position 8 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 9 26) (end 9 32)) (probe (position 9 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 10 26) (end 10 32)) (probe (position 10 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 11 26) (end 11 32)) (probe (position 11 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 12 26) (end 12 32)) (probe (position 12 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 13 26) (end 13 32)) (probe (position 13 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 14 26) (end 14 32)) (probe (position 14 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 3 36) (end 3 42)) (probe (position 3 36))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data"))) (kind featureTyping) (ordinal 0) (authored-target "Signal")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 2 44) (end 2 65)) (probe (position 2 44))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Signal::value"))) (kind featureTyping) (ordinal 0) (authored-target "ScalarValues::Boolean")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/scalar_values.md") (qualified-name "ScalarValues::Boolean")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 17 26) (end 17 36)) (probe (position 17 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::controller"))) (kind featureTyping) (ordinal 0) (authored-target "Controller")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 18 26) (end 18 34)) (probe (position 18 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint01"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 19 26) (end 19 34)) (probe (position 19 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint02"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 20 26) (end 20 34)) (probe (position 20 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint03"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 21 26) (end 21 34)) (probe (position 21 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint04"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 22 26) (end 22 34)) (probe (position 22 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint05"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 23 26) (end 23 34)) (probe (position 23 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint06"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 24 26) (end 24 34)) (probe (position 24 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint07"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 25 26) (end 25 34)) (probe (position 25 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint08"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 26 26) (end 26 34)) (probe (position 26 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint09"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 27 26) (end 27 34)) (probe (position 27 26))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::endpoint10"))) (kind featureTyping) (ordinal 0) (authored-target "Endpoint")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 28 34) (end 28 49)) (probe (position 28 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint01::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 28 53) (end 28 73)) (probe (position 28 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link01"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel01")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel01")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 34) (end 29 49)) (probe (position 29 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint02::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 29 53) (end 29 73)) (probe (position 29 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link02"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel02")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel02")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 30 34) (end 30 49)) (probe (position 30 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint03::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 30 53) (end 30 73)) (probe (position 30 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link03"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel03")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel03")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 34) (end 31 49)) (probe (position 31 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint04::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 31 53) (end 31 73)) (probe (position 31 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link04"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel04")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel04")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 32 34) (end 32 49)) (probe (position 32 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint05::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 32 53) (end 32 73)) (probe (position 32 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link05"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel05")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel05")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 33 34) (end 33 49)) (probe (position 33 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint06::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 33 53) (end 33 73)) (probe (position 33 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link06"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel06")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel06")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 34 34) (end 34 49)) (probe (position 34 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint07::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 34 53) (end 34 73)) (probe (position 34 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link07"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel07")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel07")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 35 34) (end 35 49)) (probe (position 35 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint08::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 35 53) (end 35 73)) (probe (position 35 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link08"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel08")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel08")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 36 34) (end 36 49)) (probe (position 36 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint09::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 36 53) (end 36 73)) (probe (position 36 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link09"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel09")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel09")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 37 34) (end 37 49)) (probe (position 37 34))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 0) (authored-target "endpoint10::data")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Endpoint::data")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 37 53) (end 37 73)) (probe (position 37 53))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network::link10"))) (kind memberAccessOperand) (ordinal 1) (authored-target "controller::channel10")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::Controller::channel10")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 39 20) (end 39 39)) (probe (position 39 20))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::topology"))) (kind featureTyping) (ordinal 0) (authored-target "InterconnectionView")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml.library/standard_view_definitions.md") (qualified-name "StandardViewDefinitions::InterconnectionView")))))
    )
  )
  (query (document "memory://snapshot/model.sysml") (range (start 39 49) (end 39 56)) (probe (position 39 49))
    (reference (id (source (node (document "memory://snapshot/model.sysml") (path (named (kind package) (name "CrowdedPorts")) (named (kind view) (name "topology")) (anonymous (kind expose) (ordinal 0))))) (kind viewExpose) (ordinal 0) (authored-target "network")
      (outcome (status resolved) (target (node (document "memory://snapshot/model.sysml") (qualified-name "CrowdedPorts::network")))))
    )
  )
)
~~~
# GENERATED
## diagram.json
~~~json
{
  "schemaVersion": 17,
  "modelDigest": "blake3:591134de0e224c13aac9fe425decbb79a388787f6b12b56b9d52dc419c007997",
  "documents": [
    {
      "uri": "memory://snapshot/model.sysml",
      "sourceDomain": "workspace"
    }
  ],
  "sources": [
    {
      "document": 0,
      "range": [
        3,
        29,
        3,
        33
      ]
    },
    {
      "document": 0,
      "range": [
        3,
        36,
        3,
        42
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        13,
        5,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        5,
        26,
        5,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        13,
        6,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        6,
        26,
        6,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        13,
        7,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        7,
        26,
        7,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        13,
        8,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        8,
        26,
        8,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        13,
        9,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        9,
        26,
        9,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        13,
        10,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        10,
        26,
        10,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        13,
        11,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        11,
        26,
        11,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        13,
        12,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        12,
        26,
        12,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        13,
        13,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        13,
        26,
        13,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        13,
        14,
        22
      ]
    },
    {
      "document": 0,
      "range": [
        14,
        26,
        14,
        32
      ]
    },
    {
      "document": 0,
      "range": [
        16,
        9,
        16,
        16
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        13,
        17,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        17,
        26,
        17,
        36
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        13,
        18,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        18,
        26,
        18,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        13,
        19,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        19,
        26,
        19,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        13,
        20,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        20,
        26,
        20,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        13,
        21,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        21,
        26,
        21,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        13,
        22,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        22,
        26,
        22,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        13,
        23,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        23,
        26,
        23,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        13,
        24,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        24,
        26,
        24,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        13,
        25,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        25,
        26,
        25,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        13,
        26,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        26,
        26,
        26,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        13,
        27,
        23
      ]
    },
    {
      "document": 0,
      "range": [
        27,
        26,
        27,
        34
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        19,
        28,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        34,
        28,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        28,
        53,
        28,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        19,
        29,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        34,
        29,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        29,
        53,
        29,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        19,
        30,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        34,
        30,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        30,
        53,
        30,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        19,
        31,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        34,
        31,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        31,
        53,
        31,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        19,
        32,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        34,
        32,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        32,
        53,
        32,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        19,
        33,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        34,
        33,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        33,
        53,
        33,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        19,
        34,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        34,
        34,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        34,
        53,
        34,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        19,
        35,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        34,
        35,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        35,
        53,
        35,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        19,
        36,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        34,
        36,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        36,
        53,
        36,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        19,
        37,
        25
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        34,
        37,
        49
      ]
    },
    {
      "document": 0,
      "range": [
        37,
        53,
        37,
        73
      ]
    },
    {
      "document": 0,
      "range": [
        39,
        9,
        39,
        17
      ]
    }
  ],
  "references": [
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel01"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel02"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel03"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel04"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel05"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel06"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel07"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel08"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel09"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Controller::channel10"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Endpoint"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Endpoint::data"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::Signal"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::controller"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint01"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint02"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint03"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint04"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint05"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint06"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint07"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint08"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint09"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::endpoint10"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link01"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link02"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link03"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link04"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link05"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link06"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link07"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link08"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link09"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::network::link10"
    },
    {
      "document": 0,
      "kind": "qualified-name",
      "qualifiedName": "CrowdedPorts::topology"
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "typing",
      "source": 1
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "typing",
      "source": 2
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "typing",
      "source": 3
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "typing",
      "source": 4
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "typing",
      "source": 5
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "typing",
      "source": 6
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "typing",
      "source": 7
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "typing",
      "source": 8
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "typing",
      "source": 9
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "typing",
      "source": 10
    },
    {
      "kind": "relationship",
      "ordinal": 32,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 34,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 36,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 38,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 40,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 42,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 44,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 46,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 48,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 50,
      "relationshipKind": "connection",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 59,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 67,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 75,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 83,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 91,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 99,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 107,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 115,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 123,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 131,
      "relationshipKind": "typing",
      "source": 12
    },
    {
      "kind": "relationship",
      "ordinal": 0,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 11,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 13,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 15,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 17,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 19,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 21,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 23,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 25,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 27,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 29,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 31,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 33,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 35,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 37,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 39,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 41,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 43,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 45,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 47,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 49,
      "relationshipKind": "containment",
      "source": 14
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 2,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 3,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 4,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 5,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 6,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 7,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 8,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 9,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 10,
      "relationshipKind": "noncomposite-membership",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 1,
      "relationshipKind": "typing",
      "source": 15
    },
    {
      "kind": "relationship",
      "ordinal": 12,
      "relationshipKind": "noncomposite-membership",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 55,
      "relationshipKind": "typing",
      "source": 16
    },
    {
      "kind": "relationship",
      "ordinal": 14,
      "relationshipKind": "noncomposite-membership",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 63,
      "relationshipKind": "typing",
      "source": 17
    },
    {
      "kind": "relationship",
      "ordinal": 16,
      "relationshipKind": "noncomposite-membership",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 71,
      "relationshipKind": "typing",
      "source": 18
    },
    {
      "kind": "relationship",
      "ordinal": 18,
      "relationshipKind": "noncomposite-membership",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 79,
      "relationshipKind": "typing",
      "source": 19
    },
    {
      "kind": "relationship",
      "ordinal": 20,
      "relationshipKind": "noncomposite-membership",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 87,
      "relationshipKind": "typing",
      "source": 20
    },
    {
      "kind": "relationship",
      "ordinal": 22,
      "relationshipKind": "noncomposite-membership",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 95,
      "relationshipKind": "typing",
      "source": 21
    },
    {
      "kind": "relationship",
      "ordinal": 24,
      "relationshipKind": "noncomposite-membership",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 103,
      "relationshipKind": "typing",
      "source": 22
    },
    {
      "kind": "relationship",
      "ordinal": 26,
      "relationshipKind": "noncomposite-membership",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 111,
      "relationshipKind": "typing",
      "source": 23
    },
    {
      "kind": "relationship",
      "ordinal": 28,
      "relationshipKind": "noncomposite-membership",
      "source": 24
    },
    {
      "kind": "relationship",
      "ordinal": 119,
      "relationshipKind": "typing",
      "source": 24
    },
    {
      "kind": "relationship",
      "ordinal": 30,
      "relationshipKind": "noncomposite-membership",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 127,
      "relationshipKind": "typing",
      "source": 25
    },
    {
      "kind": "relationship",
      "ordinal": 135,
      "relationshipKind": "memberAccessOperand",
      "source": 26
    },
    {
      "kind": "relationship",
      "ordinal": 136,
      "relationshipKind": "memberAccessOperand",
      "source": 26
    },
    {
      "kind": "relationship",
      "ordinal": 141,
      "relationshipKind": "memberAccessOperand",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 142,
      "relationshipKind": "memberAccessOperand",
      "source": 27
    },
    {
      "kind": "relationship",
      "ordinal": 147,
      "relationshipKind": "memberAccessOperand",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 148,
      "relationshipKind": "memberAccessOperand",
      "source": 28
    },
    {
      "kind": "relationship",
      "ordinal": 153,
      "relationshipKind": "memberAccessOperand",
      "source": 29
    },
    {
      "kind": "relationship",
      "ordinal": 154,
      "relationshipKind": "memberAccessOperand",
      "source": 29
    },
    {
      "kind": "relationship",
      "ordinal": 159,
      "relationshipKind": "memberAccessOperand",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 160,
      "relationshipKind": "memberAccessOperand",
      "source": 30
    },
    {
      "kind": "relationship",
      "ordinal": 165,
      "relationshipKind": "memberAccessOperand",
      "source": 31
    },
    {
      "kind": "relationship",
      "ordinal": 166,
      "relationshipKind": "memberAccessOperand",
      "source": 31
    },
    {
      "kind": "relationship",
      "ordinal": 171,
      "relationshipKind": "memberAccessOperand",
      "source": 32
    },
    {
      "kind": "relationship",
      "ordinal": 172,
      "relationshipKind": "memberAccessOperand",
      "source": 32
    },
    {
      "kind": "relationship",
      "ordinal": 177,
      "relationshipKind": "memberAccessOperand",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 178,
      "relationshipKind": "memberAccessOperand",
      "source": 33
    },
    {
      "kind": "relationship",
      "ordinal": 183,
      "relationshipKind": "memberAccessOperand",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 184,
      "relationshipKind": "memberAccessOperand",
      "source": 34
    },
    {
      "kind": "relationship",
      "ordinal": 189,
      "relationshipKind": "memberAccessOperand",
      "source": 35
    },
    {
      "kind": "relationship",
      "ordinal": 190,
      "relationshipKind": "memberAccessOperand",
      "source": 35
    }
  ],
  "selectedView": {
    "reference": 36,
    "kind": "interconnection-view",
    "name": "topology",
    "source": 75
  },
  "completeness": {
    "status": "complete",
    "reasons": []
  },
  "projection": {
    "edges": [
      {
        "kind": "containment",
        "navigation": 23,
        "origin": 11,
        "provenance": "authored",
        "reference": 67,
        "source": 0,
        "target": 11
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 2,
        "origin": 12,
        "provenance": "implied",
        "reference": 88,
        "source": 11,
        "target": 12
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 4,
        "origin": 13,
        "provenance": "implied",
        "reference": 89,
        "source": 11,
        "target": 13
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 6,
        "origin": 14,
        "provenance": "implied",
        "reference": 90,
        "source": 11,
        "target": 14
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 8,
        "origin": 15,
        "provenance": "implied",
        "reference": 91,
        "source": 11,
        "target": 15
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 10,
        "origin": 16,
        "provenance": "implied",
        "reference": 92,
        "source": 11,
        "target": 16
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 12,
        "origin": 17,
        "provenance": "implied",
        "reference": 93,
        "source": 11,
        "target": 17
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 14,
        "origin": 18,
        "provenance": "implied",
        "reference": 94,
        "source": 11,
        "target": 18
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 16,
        "origin": 19,
        "provenance": "implied",
        "reference": 95,
        "source": 11,
        "target": 19
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 18,
        "origin": 20,
        "provenance": "implied",
        "reference": 96,
        "source": 11,
        "target": 20
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 20,
        "origin": 21,
        "provenance": "implied",
        "reference": 97,
        "source": 11,
        "target": 21
      },
      {
        "kind": "containment",
        "navigation": 25,
        "origin": 22,
        "provenance": "authored",
        "reference": 68,
        "source": 0,
        "target": 22
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 23,
        "provenance": "implied",
        "reference": 99,
        "source": 22,
        "target": 23
      },
      {
        "kind": "containment",
        "navigation": 27,
        "origin": 24,
        "provenance": "authored",
        "reference": 69,
        "source": 0,
        "target": 24
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 25,
        "provenance": "implied",
        "reference": 101,
        "source": 24,
        "target": 25
      },
      {
        "kind": "containment",
        "navigation": 29,
        "origin": 26,
        "provenance": "authored",
        "reference": 70,
        "source": 0,
        "target": 26
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 27,
        "provenance": "implied",
        "reference": 103,
        "source": 26,
        "target": 27
      },
      {
        "kind": "containment",
        "navigation": 31,
        "origin": 28,
        "provenance": "authored",
        "reference": 71,
        "source": 0,
        "target": 28
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 29,
        "provenance": "implied",
        "reference": 105,
        "source": 28,
        "target": 29
      },
      {
        "kind": "containment",
        "navigation": 33,
        "origin": 30,
        "provenance": "authored",
        "reference": 72,
        "source": 0,
        "target": 30
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 31,
        "provenance": "implied",
        "reference": 107,
        "source": 30,
        "target": 31
      },
      {
        "kind": "containment",
        "navigation": 35,
        "origin": 32,
        "provenance": "authored",
        "reference": 73,
        "source": 0,
        "target": 32
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 33,
        "provenance": "implied",
        "reference": 109,
        "source": 32,
        "target": 33
      },
      {
        "kind": "containment",
        "navigation": 37,
        "origin": 34,
        "provenance": "authored",
        "reference": 74,
        "source": 0,
        "target": 34
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 35,
        "provenance": "implied",
        "reference": 111,
        "source": 34,
        "target": 35
      },
      {
        "kind": "containment",
        "navigation": 39,
        "origin": 36,
        "provenance": "authored",
        "reference": 75,
        "source": 0,
        "target": 36
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 37,
        "provenance": "implied",
        "reference": 113,
        "source": 36,
        "target": 37
      },
      {
        "kind": "containment",
        "navigation": 41,
        "origin": 38,
        "provenance": "authored",
        "reference": 76,
        "source": 0,
        "target": 38
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 39,
        "provenance": "implied",
        "reference": 115,
        "source": 38,
        "target": 39
      },
      {
        "kind": "containment",
        "navigation": 43,
        "origin": 40,
        "provenance": "authored",
        "reference": 77,
        "source": 0,
        "target": 40
      },
      {
        "kind": "noncomposite-membership",
        "navigation": 0,
        "origin": 41,
        "provenance": "implied",
        "reference": 117,
        "source": 40,
        "target": 41
      },
      {
        "kind": "containment",
        "navigation": 45,
        "origin": 1,
        "provenance": "authored",
        "reference": 78,
        "source": 0,
        "target": 1
      },
      {
        "kind": "connector",
        "navigation": 46,
        "origin": 1,
        "provenance": "authored",
        "reference": 47,
        "source": 23,
        "target": 12
      },
      {
        "kind": "containment",
        "navigation": 48,
        "origin": 2,
        "provenance": "authored",
        "reference": 79,
        "source": 0,
        "target": 2
      },
      {
        "kind": "connector",
        "navigation": 49,
        "origin": 2,
        "provenance": "authored",
        "reference": 48,
        "source": 25,
        "target": 13
      },
      {
        "kind": "containment",
        "navigation": 51,
        "origin": 3,
        "provenance": "authored",
        "reference": 80,
        "source": 0,
        "target": 3
      },
      {
        "kind": "connector",
        "navigation": 52,
        "origin": 3,
        "provenance": "authored",
        "reference": 49,
        "source": 27,
        "target": 14
      },
      {
        "kind": "containment",
        "navigation": 54,
        "origin": 4,
        "provenance": "authored",
        "reference": 81,
        "source": 0,
        "target": 4
      },
      {
        "kind": "connector",
        "navigation": 55,
        "origin": 4,
        "provenance": "authored",
        "reference": 50,
        "source": 29,
        "target": 15
      },
      {
        "kind": "containment",
        "navigation": 57,
        "origin": 5,
        "provenance": "authored",
        "reference": 82,
        "source": 0,
        "target": 5
      },
      {
        "kind": "connector",
        "navigation": 58,
        "origin": 5,
        "provenance": "authored",
        "reference": 51,
        "source": 31,
        "target": 16
      },
      {
        "kind": "containment",
        "navigation": 60,
        "origin": 6,
        "provenance": "authored",
        "reference": 83,
        "source": 0,
        "target": 6
      },
      {
        "kind": "connector",
        "navigation": 61,
        "origin": 6,
        "provenance": "authored",
        "reference": 52,
        "source": 33,
        "target": 17
      },
      {
        "kind": "containment",
        "navigation": 63,
        "origin": 7,
        "provenance": "authored",
        "reference": 84,
        "source": 0,
        "target": 7
      },
      {
        "kind": "connector",
        "navigation": 64,
        "origin": 7,
        "provenance": "authored",
        "reference": 53,
        "source": 35,
        "target": 18
      },
      {
        "kind": "containment",
        "navigation": 66,
        "origin": 8,
        "provenance": "authored",
        "reference": 85,
        "source": 0,
        "target": 8
      },
      {
        "kind": "connector",
        "navigation": 67,
        "origin": 8,
        "provenance": "authored",
        "reference": 54,
        "source": 37,
        "target": 19
      },
      {
        "kind": "containment",
        "navigation": 69,
        "origin": 9,
        "provenance": "authored",
        "reference": 86,
        "source": 0,
        "target": 9
      },
      {
        "kind": "connector",
        "navigation": 70,
        "origin": 9,
        "provenance": "authored",
        "reference": 55,
        "source": 39,
        "target": 20
      },
      {
        "kind": "containment",
        "navigation": 72,
        "origin": 10,
        "provenance": "authored",
        "reference": 87,
        "source": 0,
        "target": 10
      },
      {
        "kind": "connector",
        "navigation": 73,
        "origin": 10,
        "provenance": "authored",
        "reference": 56,
        "source": 41,
        "target": 21
      }
    ],
    "exposedRoots": [
      0
    ],
    "kind": "interconnection-view",
    "metadata": {
      "connectors": [
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ],
      "parts": [
        0,
        11,
        22,
        24,
        26,
        28,
        30,
        32,
        34,
        36,
        38,
        40
      ],
      "portFamilies": [
        {
          "connectors": [
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10
          ],
          "general": [
            {
              "label": "Signal",
              "reference": 13
            }
          ],
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      ],
      "ports": [
        12,
        13,
        14,
        15,
        16,
        17,
        18,
        19,
        20,
        21,
        23,
        25,
        27,
        29,
        31,
        33,
        35,
        37,
        39,
        41
      ]
    },
    "nodes": [
      {
        "compartments": [
          {
            "kind": "parts",
            "members": [
              11,
              22,
              24,
              26,
              28,
              30,
              32,
              34,
              36,
              38,
              40
            ],
            "provenance": "direct"
          },
          {
            "kind": "connections",
            "members": [
              1,
              2,
              3,
              4,
              5,
              6,
              7,
              8,
              9,
              10
            ],
            "provenance": "direct"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "network",
        "notationRole": "usage",
        "owner": null,
        "presentationKey": "p:7f54974b17bee3b8401591314d1fc36b021a3e03cf24198957b779bbfcf70dd7",
        "reference": 14,
        "source": 22,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link01",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:9f8f035e3714f09f040b613d73cc98e4649c3ee49ac345577867377712d9406d",
        "reference": 26,
        "source": 45,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link02",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:72807c65637653b32edc2a067b8afab9f3cbe8434cb77753200f38936e6478bc",
        "reference": 27,
        "source": 48,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link03",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:04a83403b7a427da6d86cb4c40fd5f9d9a308911da7ccd8d899b8f05086d66c8",
        "reference": 28,
        "source": 51,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link04",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:f160356b73bc1af554f3f9c4bc916e6cd560a1c36b0b355e6714104a96716b46",
        "reference": 29,
        "source": 54,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link05",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:d424b152eca6ea52b9f8caeb7d107b5d70e5a4010e6a83070048e45618227262",
        "reference": 30,
        "source": 57,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link06",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:9598b9004bb2fb69118b0951390b0d50aec0e7fbd5f2665a85b6df334eff3a30",
        "reference": 31,
        "source": 60,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link07",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:fba85014297574e46284900788b70c465cddd9df73a871e92889d8362c2913c3",
        "reference": 32,
        "source": 63,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link08",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:4a29f30be7391177bd0fde7f3d0d6e25680e59c820e78e41316abb4e0f16c367",
        "reference": 33,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link09",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:e5c7e9a9dda9a549ad94dfc29b1cfc995f8369de2adf4e6026d7048ac06ea3ab",
        "reference": 34,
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
        "metaclass": "ConnectionUsage",
        "multiplicity": null,
        "name": "link10",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8c2f220469842542539c1d8cd13cafd598e2bbbf8aacd40dcb6ba6c948f15e2e",
        "reference": 35,
        "source": 72,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "absent"
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              12,
              13,
              14,
              15,
              16,
              17,
              18,
              19,
              20,
              21
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "controller",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:08881b734d8607c9a1b6ee49f369e611b7b6759ad68c9b7a2c1f1d4f54d6c6b6",
        "reference": 15,
        "source": 23,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Controller",
              "reference": 0
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel01",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:045f7279e884ae192e93993fcc1dd5b0e19dfc598e3877fabc2f5454fa008f5a",
        "reference": 1,
        "source": 2,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel02",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:57e7d66a656b04862e2b19c51d00f130330ebbf20449734da6b5ba0c06dd767f",
        "reference": 2,
        "source": 4,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel03",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:4f53d5af166703c8417e428a92a3613618613392855404903e822e6448b12079",
        "reference": 3,
        "source": 6,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel04",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:b1c220cf8859f5987a200b761be4d119a15882fa6c078817752d71d29aa0ee6d",
        "reference": 4,
        "source": 8,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel05",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:10e4942741b7ec78f85ad9e24d48c76f3ed98c27bcf422cd9730aac821689a59",
        "reference": 5,
        "source": 10,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel06",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:6b4ae40b44896698b88dd1272ea1f173fbba37c3b636ce3d8e00eb3fc45b21d6",
        "reference": 6,
        "source": 12,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel07",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:566873f27fb2c9ba1cfb5347c84b020ceb48aa5384fd13d719e05cd3916fbe4a",
        "reference": 7,
        "source": 14,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel08",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:70de24b17576796bad7aa812c9cc1480d73c2a8ebc81b8a19b41ab851376f04f",
        "reference": 8,
        "source": 16,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel09",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:68698294fdb9aab6b2fd532f2b4411659bb3c55fa0646c8058ee39311b7256a7",
        "reference": 9,
        "source": 18,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": true,
        "direction": null,
        "featureDirection": "in",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "channel10",
        "notationRole": "usage",
        "owner": 11,
        "presentationKey": "p:dda07c1fb5e3f158aa972ca88559df81a53917f416f2fb2cf8ee4ab1e4780e74",
        "reference": 10,
        "source": 20,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              23
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint01",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:a42238c24891fe0a1c50d8fb0e8b734c1f8a2b643e75abc3d661ccd018668721",
        "reference": 16,
        "source": 25,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 22,
        "presentationKey": "p:72ad846fd2e825e6c95cdf6d2941362e4ab1151798c9344973168a0877321b3c",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              25
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint02",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:82c042fe57f21db84f7ad84eed9ca73d3bfc4bfcbe5bed19fb341e91c1cf1c7f",
        "reference": 17,
        "source": 27,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 24,
        "presentationKey": "p:f7844881d59465301a296b826ad4dd6e5a715bf37076739fb0a20915612fbff7",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              27
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint03",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:b153e868e4ed87d5e3dfe36d604d6e9630d8c3d47923725ec3d65879663779b1",
        "reference": 18,
        "source": 29,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 26,
        "presentationKey": "p:de7e4ce0e0f73caa646875cc18dba2433b35d73aff0fa5a96a9b9df8b22861ec",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              29
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint04",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:ec3b4941adc8bf92401b582c61dd17d704b44bb8609fc650e4e64ebeef491c4b",
        "reference": 19,
        "source": 31,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 28,
        "presentationKey": "p:c389f4988849be23d0adb6cbeb3b996cb11ac451dfe1d820247d4ed9c5265721",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              31
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint05",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:98f957024d2b42d96f2dbde032f4e0c08a0522fb21ffd1dd783d5735a869de39",
        "reference": 20,
        "source": 33,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 30,
        "presentationKey": "p:88fdccac120dfc577b67332ce7bd5c5ef0cf7c03f4c869e2107f454262b77bc7",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              33
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint06",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:7801745c38b14403f0945dd2f4754eaba03d373801dc96bb6072fd36ae736d45",
        "reference": 21,
        "source": 35,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 32,
        "presentationKey": "p:4fdf89008ccaa01ca970278456c404c421e9d4e19ba5fafcc94d75a67afda0ab",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              35
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint07",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:5ab5bb01f96ae77e875e789f5445cfb0cb2931349cbe421848952b101b4d4e3f",
        "reference": 22,
        "source": 37,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 34,
        "presentationKey": "p:18cb121b01918c1fd82c609858cd2ac4005b16dc8a1c73ae8d2b6dec7b3e9b49",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              37
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint08",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:ec8ea07bd953779f92b6f61781a0431ec1dd8b2b714435c9249a60cf5b5ff787",
        "reference": 23,
        "source": 39,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 36,
        "presentationKey": "p:7e993de94f98e0da8cee3a89501194fce1e8e9bd6d19c3eec4f43f3857817bfc",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              39
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint09",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:8a44a019deede058ddf163327002f88c2ce8871692170773e268ca51d16e99ad",
        "reference": 24,
        "source": 41,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 38,
        "presentationKey": "p:9f1015e56ddee6a6bee2f7eec52d59919466ecc71afb890ee50fd5deafa6521c",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      },
      {
        "compartments": [
          {
            "kind": "ports",
            "members": [
              41
            ],
            "provenance": "inherited"
          }
        ],
        "conjugated": false,
        "direction": null,
        "featureDirection": null,
        "metaclass": "PartUsage",
        "multiplicity": null,
        "name": "endpoint10",
        "notationRole": "usage",
        "owner": 0,
        "presentationKey": "p:37d7f54809e0828887ad85e6b0ca243a0baa0a318466e03980e59daebb5de8e1",
        "reference": 25,
        "source": 43,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Endpoint",
              "reference": 11
            }
          ]
        }
      },
      {
        "compartments": [],
        "conjugated": false,
        "direction": null,
        "featureDirection": "out",
        "metaclass": "PortUsage",
        "multiplicity": null,
        "name": "data",
        "notationRole": "usage",
        "owner": 40,
        "presentationKey": "p:3cd46dfaf74c1bf3355441c61b6bccf6e0418e49b9311f49953df1644cefabed",
        "reference": 12,
        "source": 0,
        "stateSubaction": null,
        "successionGuard": null,
        "typing": {
          "status": "resolved",
          "types": [
            {
              "label": "Signal",
              "reference": 13
            }
          ]
        }
      }
    ],
    "relationships": [
      {
        "kind": "typing",
        "navigation": 24,
        "provenance": "authored",
        "reference": 98,
        "source": 11,
        "target": {
          "reference": 0,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 3,
        "provenance": "authored",
        "reference": 37,
        "source": 12,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 5,
        "provenance": "authored",
        "reference": 38,
        "source": 13,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 7,
        "provenance": "authored",
        "reference": 39,
        "source": 14,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 9,
        "provenance": "authored",
        "reference": 40,
        "source": 15,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 11,
        "provenance": "authored",
        "reference": 41,
        "source": 16,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 13,
        "provenance": "authored",
        "reference": 42,
        "source": 17,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 15,
        "provenance": "authored",
        "reference": 43,
        "source": 18,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 17,
        "provenance": "authored",
        "reference": 44,
        "source": 19,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 19,
        "provenance": "authored",
        "reference": 45,
        "source": 20,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 21,
        "provenance": "authored",
        "reference": 46,
        "source": 21,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 26,
        "provenance": "authored",
        "reference": 100,
        "source": 22,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 57,
        "source": 23,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 28,
        "provenance": "authored",
        "reference": 102,
        "source": 24,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 58,
        "source": 25,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 30,
        "provenance": "authored",
        "reference": 104,
        "source": 26,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 59,
        "source": 27,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 32,
        "provenance": "authored",
        "reference": 106,
        "source": 28,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 60,
        "source": 29,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 34,
        "provenance": "authored",
        "reference": 108,
        "source": 30,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 61,
        "source": 31,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 36,
        "provenance": "authored",
        "reference": 110,
        "source": 32,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 62,
        "source": 33,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 38,
        "provenance": "authored",
        "reference": 112,
        "source": 34,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 63,
        "source": 35,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 40,
        "provenance": "authored",
        "reference": 114,
        "source": 36,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 64,
        "source": 37,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 42,
        "provenance": "authored",
        "reference": 116,
        "source": 38,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 65,
        "source": 39,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 44,
        "provenance": "authored",
        "reference": 118,
        "source": 40,
        "target": {
          "reference": 11,
          "status": "resolved"
        }
      },
      {
        "kind": "typing",
        "navigation": 1,
        "provenance": "authored",
        "reference": 66,
        "source": 41,
        "target": {
          "reference": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 46,
        "provenance": "authored",
        "reference": 119,
        "source": 1,
        "target": {
          "node": 23,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 47,
        "provenance": "authored",
        "reference": 120,
        "source": 1,
        "target": {
          "node": 12,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 49,
        "provenance": "authored",
        "reference": 121,
        "source": 2,
        "target": {
          "node": 25,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 50,
        "provenance": "authored",
        "reference": 122,
        "source": 2,
        "target": {
          "node": 13,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 52,
        "provenance": "authored",
        "reference": 123,
        "source": 3,
        "target": {
          "node": 27,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 53,
        "provenance": "authored",
        "reference": 124,
        "source": 3,
        "target": {
          "node": 14,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 55,
        "provenance": "authored",
        "reference": 125,
        "source": 4,
        "target": {
          "node": 29,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 56,
        "provenance": "authored",
        "reference": 126,
        "source": 4,
        "target": {
          "node": 15,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 58,
        "provenance": "authored",
        "reference": 127,
        "source": 5,
        "target": {
          "node": 31,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 59,
        "provenance": "authored",
        "reference": 128,
        "source": 5,
        "target": {
          "node": 16,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 61,
        "provenance": "authored",
        "reference": 129,
        "source": 6,
        "target": {
          "node": 33,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 62,
        "provenance": "authored",
        "reference": 130,
        "source": 6,
        "target": {
          "node": 17,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 64,
        "provenance": "authored",
        "reference": 131,
        "source": 7,
        "target": {
          "node": 35,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 65,
        "provenance": "authored",
        "reference": 132,
        "source": 7,
        "target": {
          "node": 18,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 67,
        "provenance": "authored",
        "reference": 133,
        "source": 8,
        "target": {
          "node": 37,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 68,
        "provenance": "authored",
        "reference": 134,
        "source": 8,
        "target": {
          "node": 19,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 70,
        "provenance": "authored",
        "reference": 135,
        "source": 9,
        "target": {
          "node": 39,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 71,
        "provenance": "authored",
        "reference": 136,
        "source": 9,
        "target": {
          "node": 20,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 73,
        "provenance": "authored",
        "reference": 137,
        "source": 10,
        "target": {
          "node": 41,
          "status": "resolved"
        }
      },
      {
        "kind": "memberAccessOperand",
        "navigation": 74,
        "provenance": "authored",
        "reference": 138,
        "source": 10,
        "target": {
          "node": 21,
          "status": "resolved"
        }
      }
    ],
    "scene": {
      "kind": "interconnection"
    }
  }
}

~~~
