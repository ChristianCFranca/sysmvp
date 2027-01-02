//! Create View: the refactoring that declares a standard view of the element at the cursor, and
//! what the created view then shows.

use std::path::Path;

use serde_json::json;

use super::harness::TestSession;

const KIND: &str = "refactor.sysmvp.createView";
/// How the title ends that offers a view of an element's trace.
const TRACE: &str = ": General View of its traceability...";

fn library(root: &Path) {
    let systems = root.join("SysML_Systems_Library-2.0.0");
    std::fs::create_dir_all(&systems).expect("standard-library root");
    std::fs::write(
        systems.join("StandardViewDefinitions.sysml"),
        concat!(
            "standard library package StandardViewDefinitions { ",
            "view def GeneralView; view def InterconnectionView; view def SequenceView; ",
            "view def StateTransitionView; view def ActionFlowView; view def GridView; ",
            "}\n",
        ),
    )
    .expect("standard view definitions");
    std::fs::write(
        systems.join("Views.sysml"),
        "standard library package Views { abstract rendering renderings; rendering asElementTable :> renderings; rendering asTreeDiagram :> renderings; }",
    )
    .expect("table rendering definition");
}

struct Model {
    session: TestSession,
    uri: String,
    text: String,
    version: i32,
    /// The code action kinds the server tells the client it answers with.
    offered_kinds: Vec<String>,
}

impl Model {
    fn open(
        text: &str,
        library_paths: serde_json::Value,
    ) -> (Self, tempfile::TempDir, tempfile::TempDir) {
        let stdlib = tempfile::tempdir().expect("standard-library fixture");
        library(stdlib.path());
        let root = tempfile::tempdir().expect("model workspace");
        let path = root.path().join("Model.sysml");
        std::fs::write(&path, text).expect("model source");
        let uri = url::Url::from_file_path(&path).unwrap().to_string();
        let root_uri = url::Url::from_directory_path(root.path()).unwrap();
        let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_STDLIB", stdlib.path())]);
        let initialized = session.request("initialize", json!({
            "processId": null, "rootUri": root_uri,
            "initializationOptions": { "libraryPaths": library_paths },
            "capabilities": { "workspace": { "applyEdit": true, "workspaceEdit": { "documentChanges": true } } }
        }));
        let offered_kinds = initialized["result"]["capabilities"]["codeActionProvider"]
            ["codeActionKinds"]
            .as_array()
            .unwrap_or_else(|| panic!("code action kinds: {initialized}"))
            .iter()
            .map(|kind| kind.as_str().unwrap().to_owned())
            .collect();
        session.notify("initialized", json!({}));
        session.did_open(&uri, text, 1);
        session.wait_for_publications(&[&uri]);
        (
            Self {
                session,
                uri,
                text: text.to_owned(),
                version: 1,
                offered_kinds,
            },
            stdlib,
            root,
        )
    }

    /// The Create View actions on the name `name` declares, first occurrence.
    fn actions(&mut self, name: &str) -> Vec<serde_json::Value> {
        let (line, character) = self
            .text
            .lines()
            .enumerate()
            .find_map(|(line, text)| {
                let at = text.find(&format!(" {name}"))?;
                Some((line, at + 1))
            })
            .unwrap_or_else(|| panic!("{name} in the model"));
        let position = json!({ "line": line, "character": character });
        let response = self.session.request(
            "textDocument/codeAction",
            json!({
                "textDocument": { "uri": self.uri },
                "range": { "start": position, "end": position },
                "context": { "diagnostics": [], "only": [KIND] },
            }),
        );
        response["result"]
            .as_array()
            .unwrap_or_else(|| panic!("code actions: {response}"))
            .iter()
            .filter(|action| action["kind"] == KIND)
            .cloned()
            .collect()
    }

    /// The titles of the standard Create View actions, and not that of its trace, where `text` starts on the line holding `line`:
    /// asked for by kind as **Create View...** does, or, with `light_bulb`, as the light bulb does.
    fn titles_at(&mut self, line: &str, text: &str, light_bulb: bool) -> Vec<String> {
        let (line, character) = self
            .text
            .lines()
            .enumerate()
            .find_map(|(number, content)| {
                content
                    .contains(line)
                    .then(|| (number, content.find(text).expect("text on the line")))
            })
            .unwrap_or_else(|| panic!("{line} in the model"));
        let position = json!({ "line": line, "character": character });
        let context = if light_bulb {
            json!({ "diagnostics": [] })
        } else {
            json!({ "diagnostics": [], "only": [KIND] })
        };
        let response = self.session.request(
            "textDocument/codeAction",
            json!({
                "textDocument": { "uri": self.uri },
                "range": { "start": position, "end": position },
                "context": context,
            }),
        );
        response["result"]
            .as_array()
            .unwrap_or_else(|| panic!("code actions: {response}"))
            .iter()
            .filter(|action| action["kind"] == KIND)
            .map(|action| action["title"].as_str().unwrap().to_owned())
            .filter(|title| light_bulb || !title.ends_with(TRACE))
            .collect()
    }

    /// The element whose trace Create View offers a view of on `name`.
    fn traced(&mut self, name: &str) -> Option<String> {
        self.actions(name).iter().find_map(|action| {
            let title = action["title"].as_str().unwrap().strip_suffix(TRACE)?;
            Some(title.strip_prefix("Create View of ").unwrap().to_owned())
        })
    }

    fn titles(&mut self, name: &str) -> Vec<String> {
        self.actions(name)
            .iter()
            .map(|action| action["title"].as_str().unwrap().to_owned())
            .filter(|title| !title.ends_with(TRACE))
            .collect()
    }

    /// Apply the action titled `title` on `name`: the inserted text and the view it shows.
    fn create(&mut self, name: &str, title: &str) -> (String, String) {
        let action = self
            .actions(name)
            .into_iter()
            .find(|action| action["title"] == title)
            .unwrap_or_else(|| panic!("{title} on {name}"));
        let edits = action["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .clone();
        let [edit] = edits.as_slice() else {
            panic!("one insertion: {edits:?}");
        };
        let start = &edit["range"]["start"];
        let offset = self
            .text
            .lines()
            .take(start["line"].as_u64().unwrap() as usize)
            .map(|line| line.len() + 1)
            .sum::<usize>()
            + start["character"].as_u64().unwrap() as usize;
        let inserted = edit["newText"].as_str().unwrap().to_owned();
        self.text.insert_str(offset, &inserted);
        self.version += 1;
        self.session
            .did_change_full(&self.uri, &self.text, self.version);
        self.session.wait_for_publications(&[&self.uri]);
        assert_eq!(action["command"]["command"], "sysmvp.diagram.showView");
        let view = action["command"]["arguments"][0]
            .as_str()
            .unwrap()
            .to_owned();
        (inserted, view)
    }

    /// The product of the view whose qualified name is `view`.
    fn product(&mut self, view: &str) -> serde_json::Value {
        let catalog = self
            .session
            .request("sysmvp/diagramViews", json!({ "modelUri": self.uri }));
        let digest = catalog["result"]["modelDigest"].clone();
        let name = view.rsplit("::").next().unwrap();
        let handle = catalog["result"]["views"]
            .as_array()
            .unwrap()
            .iter()
            .find(|candidate| candidate["name"] == name)
            .unwrap_or_else(|| panic!("view {view} in {catalog}"))["handle"]
            .clone();
        let projection = self.session.request(
            "sysmvp/diagram",
            json!({ "modelUri": self.uri, "handle": handle, "expectedModelDigest": digest }),
        );
        serde_json::from_str(projection["result"]["productJson"].as_str().unwrap()).unwrap()
    }

    fn node_names(&mut self, view: &str) -> Vec<String> {
        let product = self.product(view);
        product["projection"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|node| node["name"].as_str().map(str::to_owned))
            .collect()
    }
}

const MODEL: &str = "package Shop {
    package Requirements {
        requirement fast;
        requirement cheap;
    }
    part def Engine {
        port output;
    }
    part def Car {
        part engine : Engine;
        part body;
    }
    state def Modes {
        entry; then idle;
        state idle;
        state running;
        transition idle then running;
    }
    action def Drive {
        action start;
        action steer;
        first start then steer;
    }
    use case def Buy {
        subject car : Car;
        actor customer;
    }
}
";

#[test]
fn each_kind_of_element_offers_the_views_that_fit_it() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    assert_eq!(
        model.titles("Requirements"),
        [
            "Create View of Requirements: Requirements table",
            "Create View of Requirements: General View of its contents"
        ]
    );
    assert_eq!(
        model.titles("Shop"),
        [
            "Create View of Shop: Table of its contents",
            "Create View of Shop: General View of its contents"
        ]
    );
    assert_eq!(
        model.titles("Car"),
        [
            "Create View of Car: Interconnection View",
            "Create View of Car: General View of its structure"
        ]
    );
    assert_eq!(
        model.titles("Modes"),
        ["Create View of Modes: State Transition View"]
    );
    assert_eq!(
        model.titles("Drive"),
        ["Create View of Drive: Action Flow View"]
    );
    assert_eq!(
        model.titles("Buy"),
        ["Create View of Buy: General View of the use case"]
    );
    // On a port, which no view fits, Create View... offers the views of the part it is in.
    assert_eq!(
        model.titles("output"),
        [
            "Create View of Engine: Interconnection View",
            "Create View of Engine: General View of its structure"
        ]
    );
}

/// VS Code asks only the servers that list a kind for the actions of that kind: unlisted,
/// **Create View...** finds nothing on any element.
#[test]
fn the_server_lists_create_view_among_the_kinds_it_answers_with() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    assert!(!model.actions("Shop").is_empty());
    assert!(
        model.offered_kinds.iter().any(|kind| kind == KIND),
        "{:?}",
        model.offered_kinds
    );
}

#[test]
fn a_requirements_table_goes_after_its_package_and_lists_the_requirements() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    let (inserted, view) = model.create(
        "Requirements",
        "Create View of Requirements: Requirements table",
    );
    assert_eq!(
        inserted,
        concat!(
            "    view requirementsTable : StandardViewDefinitions::GridView {\n",
            "        expose Requirements::*;\n",
            "        render Views::asElementTable;\n",
            "    }\n",
        )
    );
    // Beside the package, so that the view is not one of the members it shows.
    assert!(model
        .text
        .contains("        requirement cheap;\n    }\n    view requirementsTable"));
    assert_eq!(view, "Shop::requirementsTable");
    let product = model.product(&view);
    assert_eq!(product["projection"]["kind"], "grid-view");
    let rows = product["elementTable"]["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("an element table: {product}"))
        .iter()
        .map(|row| row["cells"][1].as_str().unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(rows, ["fast", "cheap"]);
    // Now that it exists, it is opened instead of created again.
    let titles = model.titles("Requirements");
    assert!(
        titles.contains(&"Open View: Shop::requirementsTable".to_owned()),
        "{titles:?}"
    );
    assert!(!titles.contains(&"Create View of Requirements: Requirements table".to_owned()));
}

#[test]
fn a_table_that_an_earlier_version_declared_as_a_general_view_is_opened() {
    let text = MODEL.replacen(
        "package Shop {",
        "package Shop {
    view needsTable : StandardViewDefinitions::GeneralView {
        expose Requirements::*;
        render Views::asElementTable;
    }",
        1,
    );
    let (mut model, _stdlib, _root) = Model::open(&text, json!([]));
    assert!(model
        .titles("Requirements {")
        .contains(&"Open View: Shop::needsTable".to_owned()));
}

#[test]
fn a_package_view_shows_its_members() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    let (inserted, view) =
        model.create("Shop", "Create View of Shop: General View of its contents");
    assert_eq!(
        inserted,
        concat!(
            "view shopContents : StandardViewDefinitions::GeneralView {\n",
            "    expose Shop::*;\n",
            "}\n",
        )
    );
    let names = model.node_names(&view);
    for name in ["Requirements", "Engine", "Car", "Modes", "Drive", "Buy"] {
        assert!(names.iter().any(|node| node == name), "{name} in {names:?}");
    }
}

#[test]
fn a_part_gets_an_interconnection_and_a_structure_view_right_after_it() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    let (inserted, view) = model.create("Car", "Create View of Car: Interconnection View");
    assert_eq!(
        inserted,
        concat!(
            "    view carConnections : StandardViewDefinitions::InterconnectionView {\n",
            "        expose Car;\n",
            "    }\n",
        )
    );
    // Right after the part definition's closing line.
    assert!(model
        .text
        .contains("        part body;\n    }\n    view carConnections"));
    let names = model.node_names(&view);
    assert!(names.iter().any(|node| node == "engine"), "{names:?}");

    let (inserted, view) = model.create("Car", "Create View of Car: General View of its structure");
    assert_eq!(
        inserted,
        concat!(
            "    view carStructure : StandardViewDefinitions::GeneralView {\n",
            "        expose Car::**;\n",
            "    }\n",
        )
    );
    let names = model.node_names(&view);
    for name in ["Car", "engine", "body"] {
        assert!(names.iter().any(|node| node == name), "{name} in {names:?}");
    }
}

#[test]
fn a_view_of_an_element_closed_on_its_line_stays_in_its_package() {
    let text = "package Plant { part def Pump { part rotor; } }\n";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let (_, view) = model.create("Pump", "Create View of Pump: Interconnection View");
    // Written before the package's `}`, not on the line after it, outside the package.
    assert!(model.text.trim_end().ends_with("}\n }"), "{}", model.text);
    assert_eq!(view, "Plant::pumpConnections");
    let names = model.node_names(&view);
    assert!(names.iter().any(|node| node == "rotor"), "{names:?}");
}

#[test]
fn behaviour_and_use_case_views_show_their_subject() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    let (inserted, view) = model.create("Modes", "Create View of Modes: State Transition View");
    assert_eq!(
        inserted,
        concat!(
            "    view modesStates : StandardViewDefinitions::StateTransitionView {\n",
            "        expose Modes;\n",
            "    }\n",
        )
    );
    let names = model.node_names(&view);
    assert!(names.iter().any(|node| node == "idle"), "{names:?}");

    let (_, view) = model.create("Drive", "Create View of Drive: Action Flow View");
    let names = model.node_names(&view);
    assert!(names.iter().any(|node| node == "steer"), "{names:?}");

    let (inserted, view) = model.create("Buy", "Create View of Buy: General View of the use case");
    assert_eq!(
        inserted,
        concat!(
            "    view buyView : StandardViewDefinitions::GeneralView {\n",
            "        expose Buy::**;\n",
            "    }\n",
        )
    );
    let names = model.node_names(&view);
    for name in ["Buy", "customer", "car"] {
        assert!(names.iter().any(|node| node == name), "{name} in {names:?}");
    }
}

const INTERACTIONS: &str = "\
package Building {
    part def Detector;
    part def Panel;
    item def Smoke;
    occurrence def SmokeAtNight {
        ref part detector : Detector {
            event occurrence smokeFound;
        }
        ref part panel : Panel {
            event occurrence smokeNoted;
        }
        message smoke of Smoke from detector.smokeFound to panel.smokeNoted;
    }
    occurrence lastNight : SmokeAtNight;
    occurrence def NightWatch {
        ref part detector : Detector;
        ref part panel : Panel;
        timeslice alarm {
            message warning of Smoke from detector to panel;
        }
    }
    occurrence def QuietNight {
        ref part detector : Detector;
    }
    occurrence def Storm;
    use case def Inspect {
        subject panel : Panel;
        actor guard : Detector;
    }
    use case def Evacuate {
        subject panel : Panel {
            event occurrence leaveShown;
        }
        actor guard : Detector;
        message leave of Smoke from guard to panel.leaveShown;
    }
}
";

/// How many lifelines and messages `view` draws.
fn sequence(model: &mut Model, view: &str) -> (usize, usize) {
    let product = model.product(view);
    let count = |name: &str| {
        product["projection"]["scene"][name]
            .as_array()
            .unwrap_or_else(|| panic!("{name} of a sequence scene: {product}"))
            .len()
    };
    (count("lifelines"), count("messages"))
}

#[test]
fn an_interaction_gets_a_sequence_view_of_its_messages() {
    let (mut model, _stdlib, _root) = Model::open(INTERACTIONS, json!([]));
    let (inserted, view) =
        model.create("SmokeAtNight", "Create View of SmokeAtNight: Sequence View");
    assert_eq!(
        inserted,
        concat!(
            "    view smokeAtNightSequence : StandardViewDefinitions::SequenceView {\n",
            "        expose SmokeAtNight;\n",
            "    }\n",
        )
    );
    assert_eq!(sequence(&mut model, &view), (2, 1));
    // Now that it exists, it is opened instead of created again.
    assert_eq!(
        model.titles("SmokeAtNight"),
        ["Open View: Building::smokeAtNightSequence"]
    );
}

#[test]
fn a_sequence_view_is_offered_where_it_has_something_to_draw() {
    let (mut model, _stdlib, _root) = Model::open(INTERACTIONS, json!([]));
    // The messages an occurrence inherits, and those in its timeslices, count as its own.
    assert_eq!(
        model.titles("lastNight"),
        ["Create View of lastNight: Sequence View"]
    );
    assert_eq!(
        model.titles("NightWatch"),
        ["Create View of NightWatch: Sequence View"]
    );
    // A message, or a timeslice between the parts around it, is part of that interaction.
    assert_eq!(
        model.titles("smoke of"),
        ["Create View of SmokeAtNight: Sequence View"]
    );
    assert_eq!(
        model.titles("alarm"),
        ["Create View of NightWatch: Sequence View"]
    );
    // An occurrence is an interaction from its first part on, before any message is written.
    assert_eq!(
        model.titles("QuietNight"),
        ["Create View of QuietNight: Sequence View"]
    );
    // A use case has lifelines by its subject and actors alone: it takes a message.
    assert_eq!(
        model.titles("Inspect"),
        ["Create View of Inspect: General View of the use case"]
    );
    // No lifeline, no sequence.
    assert_eq!(
        model.titles("Storm"),
        [
            "Create View of Building: Table of its contents",
            "Create View of Building: General View of its contents"
        ]
    );
    assert_eq!(
        model.titles("Evacuate"),
        [
            "Create View of Evacuate: General View of the use case",
            "Create View of Evacuate: Sequence View"
        ]
    );
    for (name, title) in [
        ("lastNight", "Create View of lastNight: Sequence View"),
        ("NightWatch", "Create View of NightWatch: Sequence View"),
        ("Evacuate", "Create View of Evacuate: Sequence View"),
    ] {
        let (_, view) = model.create(name, title);
        assert_eq!(sequence(&mut model, &view), (2, 1), "{name}");
    }
    let (_, view) = model.create("QuietNight", "Create View of QuietNight: Sequence View");
    assert_eq!(sequence(&mut model, &view), (1, 0));
}

const FLOWS: &str = "\
package Ferry {
    part def Boat;
    calc def FuelDef { in distance; calc scale { in x; return y; } return litres; }
    calc burn : FuelDef;
    calc tare { in mass; return net; }
    case def InquiryDef { subject boat : Boat; action interview; }
    case hearing : InquiryDef;
    case emptyCase { subject boat : Boat; objective; }
    analysis def StabilityDef { subject boat : Boat; action heel; }
    analysis rollStudy : StabilityDef;
    analysis emptyAnalysis { subject boat : Boat; objective; }
    verification def TiltDef { subject boat : Boat; action tilt; }
    verification tiltTest : TiltDef;
    verification emptyVerification { subject boat : Boat; objective; }
    use case def CrossDef { subject boat : Boat; action sail; }
    use case ride : CrossDef;
    use case emptyUseCase { subject boat : Boat; objective; }
    use case season { subject boat : Boat; include ride; }
    use case modes { subject boat : Boat; state moored; }
    action def EmptyAction;
}
";

/// A calculation and every kind of case have an action flow once they have a step, of their own or
/// inherited; the General View of a use case stays first.
#[test]
fn a_calculation_and_a_case_with_steps_get_an_action_flow_view_that_draws_them() {
    let (mut model, _stdlib, _root) = Model::open(FLOWS, json!([]));
    for (name, step) in [
        ("FuelDef", "scale"),
        ("burn", "scale"),
        ("InquiryDef", "interview"),
        ("hearing", "interview"),
        ("StabilityDef", "heel"),
        ("rollStudy", "heel"),
        ("TiltDef", "tilt"),
        ("tiltTest", "tilt"),
        ("CrossDef", "sail"),
        ("ride", "sail"),
        ("season", "ride"),
    ] {
        let flow = format!("Create View of {name}: Action Flow View");
        let general = format!("Create View of {name}: General View of the use case");
        let expected = match name {
            "CrossDef" | "ride" | "season" => vec![general, flow.clone()],
            _ => vec![flow.clone()],
        };
        assert_eq!(model.titles(name), expected);
        let (inserted, view) = model.create(name, &flow);
        assert!(
            inserted.contains("StandardViewDefinitions::ActionFlowView {"),
            "{inserted}"
        );
        assert!(inserted.contains(&format!("expose {name};")), "{inserted}");
        let names = model.node_names(&view);
        assert!(names.iter().any(|node| node == step), "{name}: {names:?}");
    }
}

/// A state is no step of an action flow, and an objective and a result are none either.
#[test]
fn a_calculation_and_a_case_without_steps_get_no_action_flow_view() {
    let (mut model, _stdlib, _root) = Model::open(FLOWS, json!([]));
    for name in ["tare", "emptyCase", "emptyAnalysis", "emptyVerification"] {
        assert_eq!(
            model.titles(name),
            [
                "Create View of Ferry: Table of its contents",
                "Create View of Ferry: General View of its contents"
            ],
            "{name}"
        );
    }
    for name in ["emptyUseCase", "modes"] {
        assert_eq!(
            model.titles(name),
            [format!(
                "Create View of {name}: General View of the use case"
            )]
        );
    }
    // An action is a flow before any step is written.
    assert_eq!(
        model.titles("EmptyAction"),
        ["Create View of EmptyAction: Action Flow View"]
    );
}

#[test]
fn a_taken_name_is_numbered_and_the_matrix_renders_from_its_library() {
    let text = MODEL.replace(
        "    part def Engine {",
        "    part carConnections;\n    part def Engine {",
    );
    // The package holds a part that satisfies one of its requirements.
    let text = text.replacen(
        "        requirement cheap;\n",
        "        requirement cheap;\n        part motor { satisfy fast; }\n",
        1,
    );
    // The harness has no managed libraries; this path stands in for the bundled renderings.
    let renderings = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../libraries/diagram-renderings")
        .canonicalize()
        .expect("matrix renderings library");
    let (mut model, _stdlib, _root) = Model::open(&text, json!([renderings]));
    let (inserted, _) = model.create("Car", "Create View of Car: Interconnection View");
    assert!(
        inserted.starts_with("    view carConnections2 :"),
        "{inserted}"
    );
    assert_eq!(
        model.titles("Requirements"),
        [
            "Create View of Requirements: Requirements table",
            "Create View of Requirements: Satisfaction matrix",
            "Create View of Requirements: Traceability matrix of its contents",
            "Create View of Requirements: General View of its contents"
        ]
    );
    let (inserted, view) = model.create(
        "Requirements",
        "Create View of Requirements: Satisfaction matrix",
    );
    assert_eq!(
        inserted,
        concat!(
            "    view requirementsMatrix : StandardViewDefinitions::GridView {\n",
            "        expose Requirements::**;\n",
            "        render SysMVPViewRenderings::asSatisfactionMatrix;\n",
            "    }\n",
        )
    );
    // The qualified render target resolves without an import and the view draws as a matrix.
    let product = model.product(&view);
    assert_eq!(
        product["rendering"]["kind"], "relationship-matrix",
        "{}",
        product["rendering"]
    );
    assert_eq!(
        product["rendering"]["matrix"]["relationship"],
        "satisfaction"
    );
    // `expose Requirements::**` puts the package's requirements on the grid as its rows, not the
    // package alone: a grid draws no owner around its members.
    let nodes = product["projection"]["nodes"].as_array().unwrap();
    let rows = product["projection"]["metadata"]["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("matrix rows: {}", product["projection"]["metadata"]))
        .iter()
        .map(|row| nodes[row.as_u64().unwrap() as usize]["name"].clone())
        .collect::<Vec<_>>();
    assert_eq!(rows, [json!("fast"), json!("cheap")]);
    assert_eq!(
        product["projection"]["metadata"]["cells"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    // Satisfied by a part of another package, the matrix of this one alone would be empty.
    let (mut model, _stdlib, _root) = Model::open(TRACED, json!([renderings]));
    let titles = model.titles("Specification {");
    assert!(
        titles
            .contains(&"Create View of Specification: Traceability matrix with Design".to_owned()),
        "{titles:?}"
    );
    assert!(
        !titles.iter().any(|title| title.contains("Satisfaction")),
        "{titles:?}"
    );
}

#[test]
fn a_model_suggests_views_of_its_top_level_elements_until_they_have_them() {
    let (mut model, _stdlib, _root) = Model::open(MODEL, json!([]));
    let names = |model: &mut Model| {
        let response = model
            .session
            .request("sysmvp/viewSuggestions", json!({ "projectUri": model.uri }));
        response["result"]["subjects"]
            .as_array()
            .unwrap_or_else(|| panic!("suggestions: {response}"))
            .iter()
            .map(|subject| subject["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    // In source order, at most six.
    assert_eq!(
        names(&mut model),
        ["Shop", "Requirements", "Engine", "Car", "Modes", "Drive"]
    );
    model.create("Modes", "Create View of Modes: State Transition View");
    assert_eq!(
        names(&mut model),
        ["Shop", "Requirements", "Engine", "Car", "Drive", "Buy"]
    );
}

const FLEET: &str = "package Fleet {
    port def Plug;
    part def Cell {
        port plug : Plug;
    }
    part def Power {
        part battery : Cell;
        part distribution : Cell;
        attribute mass;
    }
    state def Modes {
        entry; then idle;
        state idle;
    }
    part def Drone {
        part power : Power;
        exhibit state modes : Modes;
        connect power.battery.plug to power.distribution.plug;
    }
}
";

#[test]
fn create_view_finds_the_element_anywhere_on_its_declaration() {
    let (mut model, _stdlib, _root) = Model::open(FLEET, json!([]));
    let power = [
        "Create View of power: Interconnection View",
        "Create View of power: General View of its structure",
    ];
    // The keyword, the name and the type all mean the usage declared on the line.
    for at in ["part", "power", "Power"] {
        assert_eq!(
            model.titles_at("part power : Power;", at, false),
            power,
            "on {at}"
        );
    }
    // The light bulb offers it on the declaration's line too.
    assert_eq!(model.titles_at("part power : Power;", "Power", true), power);
    // Inside a body, Create View... finds the innermost element a view fits ...
    assert_eq!(
        model.titles_at("attribute mass;", "mass", false),
        [
            "Create View of Power: Interconnection View",
            "Create View of Power: General View of its structure"
        ]
    );
    // ... while the light bulb, asking on every cursor move, stays quiet there.
    assert!(model.titles_at("attribute mass;", "mass", true).is_empty());
    // An `exhibit state` is a state: it gets a State Transition View.
    assert_eq!(
        model.titles_at("exhibit state modes", "modes", false),
        ["Create View of modes: State Transition View"]
    );
}

#[test]
fn a_view_of_a_nested_part_goes_in_its_package_and_shows_its_connections() {
    let (mut model, _stdlib, _root) = Model::open(FLEET, json!([]));
    let (inserted, view) = model.create("power", "Create View of power: Interconnection View");
    // A package member after the definition that holds the part, not a feature of every drone.
    assert_eq!(
        inserted,
        concat!(
            "    view powerConnections : StandardViewDefinitions::InterconnectionView {\n",
            "        expose Drone::power;\n",
            "    }\n",
        )
    );
    assert!(model.text.contains("        connect power.battery.plug to power.distribution.plug;\n    }\n    view powerConnections"), "{}", model.text);
    assert_eq!(view, "Fleet::powerConnections");
    let names = model.node_names(&view);
    for name in ["battery", "distribution"] {
        assert!(names.iter().any(|node| node == name), "{name} in {names:?}");
    }
    // The connection the drone declares between them is drawn.
    let product = model.product(&view);
    assert!(
        product["projection"]["edges"]
            .as_array()
            .is_some_and(|edges| !edges.is_empty()),
        "{}",
        product["projection"]["edges"]
    );
    // Asked again, it opens the view instead of creating another.
    assert_eq!(
        model.titles_at("part power : Power;", "power", false),
        [
            "Open View: Fleet::powerConnections",
            "Create View of power: General View of its structure"
        ]
    );
}

#[test]
fn a_requirements_table_reads_a_usage_without_documentation_as_its_definition() {
    let text = "package Specs {
    requirement def EnduranceReq {
        doc /* Fly for at least 25 minutes. */
    }
    package Needs {
        requirement endurance : EnduranceReq;
        requirement custom : EnduranceReq {
            doc /* Its own words. */
        }
    }
}
";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let (_, view) = model.create("Needs", "Create View of Needs: Requirements table");
    let product = model.product(&view);
    let rows = product["elementTable"]["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("an element table: {product}"))
        .iter()
        .map(|row| {
            (
                row["cells"][1].as_str().unwrap_or_default().to_owned(),
                row["cells"][2].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    // In source order; a usage that documents nothing shows its definition's documentation.
    assert_eq!(
        rows,
        [
            (
                "endurance".to_owned(),
                "Fly for at least 25 minutes.".to_owned()
            ),
            ("custom".to_owned(), "Its own words.".to_owned()),
        ]
    );
}

/// SysML Table 23: a use case draws its objective in an `objective` compartment, and its subject
/// as `«subject» car : Car`, not as the structure of `Car`.
#[test]
fn a_use_case_view_draws_its_objective_in_a_compartment_and_its_subject_unexpanded() {
    let text = "package Shop {
    part def Car {
        part engine;
    }
    use case def Buy {
        subject car : Car;
        actor customer;
        objective {
            doc /* Own a car that runs. */
        }
    }
    view buyView : StandardViewDefinitions::GeneralView {
        expose Buy::**;
    }
}
";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let product = model.product("Shop::buyView");
    let nodes = product["projection"]["nodes"].as_array().unwrap();
    let named = |name: &str| nodes.iter().find(|node| node["name"] == name);
    assert_eq!(
        named("Buy").expect("the use case")["objective"],
        "Own a car that runs.",
        "{nodes:#?}"
    );
    assert!(
        named("objective").is_none(),
        "no objective node: {nodes:#?}"
    );
    for parameter in ["car", "customer"] {
        assert!(named(parameter).is_some(), "{parameter} in {nodes:#?}");
    }
    assert!(
        named("engine").is_none(),
        "the subject is not expanded: {nodes:#?}"
    );
}

const TRACED: &str = "package Kettle {
    package Concerns {
        part def User;
        concern def Safety {
            doc /* Children must not get burnt. */
            stakeholder user : User;
        }
        concern price;
        concern spare;
    }
    package Needs {
        requirement cool {
            frame concern safety : Concerns::Safety;
        }
        requirement cheap {
            frame Concerns::price;
        }
        requirement unframed;
    }
    package Specification {
        requirement surface;
        requirement handle;
        dependency from handle to surface;
        dependency from surface to Needs::cool;
    }
    package Design {
        part def Body {
            part shell;
        }
        part body : Body {
            satisfy Specification::surface;
        }
    }
    package Tests {
        verification def Touch {
            objective {
                verify Specification::surface;
            }
        }
    }
    package Notes {
        attribute def Remark;
    }
    package Empty;
}
";

/// The rows, the columns and the number of filled cells of a matrix.
fn matrix(model: &mut Model, view: &str) -> (Vec<String>, Vec<String>, usize) {
    let product = model.product(view);
    let nodes = product["projection"]["nodes"].as_array().unwrap();
    let metadata = &product["projection"]["metadata"];
    assert_eq!(metadata["layout"], "relationship-matrix", "{metadata}");
    let axis = |name: &str| {
        metadata[name]
            .as_array()
            .unwrap_or_else(|| panic!("matrix {name}: {metadata}"))
            .iter()
            .map(|index| {
                nodes[index.as_u64().unwrap() as usize]["name"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect::<Vec<_>>()
    };
    let cells = metadata["cells"].as_array().unwrap().len();
    (axis("rows"), axis("columns"), cells)
}

#[test]
fn a_package_gets_a_matrix_with_each_package_it_traces_to() {
    let (mut model, _stdlib, _root) = Model::open(TRACED, json!([]));
    for (package, views) in [
        (
            "Concerns {",
            &[
                "Table of its contents",
                "Traceability matrix with Needs",
                "General View of its contents",
            ][..],
        ),
        (
            "Needs {",
            &[
                "Requirements table",
                "Traceability matrix with Concerns",
                "Traceability matrix with Specification",
                "General View of its contents",
            ],
        ),
        (
            "Specification {",
            &[
                "Requirements table",
                "Traceability matrix of its contents",
                "Traceability matrix with Needs",
                "Traceability matrix with Design",
                "Traceability matrix with Tests",
                "General View of its contents",
            ],
        ),
        // Nothing here traces to anything, so a matrix would be empty.
        (
            "Notes {",
            &["Table of its contents", "General View of its contents"],
        ),
        // Neither do the packages in it: what relates their elements is theirs to show.
        ("Kettle {", &["General View of its contents"]),
        ("Empty;", &["General View of its contents"]),
    ] {
        let name = package.trim_end_matches([' ', '{', ';']);
        let expected = views
            .iter()
            .map(|view| format!("Create View of {name}: {view}"))
            .collect::<Vec<_>>();
        assert_eq!(model.titles(package), expected);
    }
}

#[test]
fn a_traceability_matrix_has_the_package_on_its_rows_and_shows_the_gaps() {
    let (mut model, _stdlib, _root) = Model::open(TRACED, json!([]));
    let (inserted, view) = model.create(
        "Needs {",
        "Create View of Needs: Traceability matrix with Concerns",
    );
    assert_eq!(
        inserted,
        concat!(
            "    view needsToConcernsTrace : StandardViewDefinitions::GridView {\n",
            "        expose Needs::*;\n",
            "        expose Concerns::*;\n",
            "    }\n",
        )
    );
    let (rows, columns, cells) = matrix(&mut model, &view);
    assert_eq!(rows, ["cool", "cheap", "unframed"]);
    assert_eq!(columns, ["User", "Safety", "price", "spare"]);
    assert_eq!(cells, 2);
    // The same two packages the other way around are the same matrix.
    assert!(model
        .titles("Concerns {")
        .contains(&"Open View: Kettle::needsToConcernsTrace".to_owned()));

    for (package, with, name) in [
        ("Specification {", "of its contents", "specificationTrace"),
        (
            "Specification {",
            "with Design",
            "specificationToDesignTrace",
        ),
        ("Specification {", "with Tests", "specificationToTestsTrace"),
        ("Specification {", "with Needs", "specificationToNeedsTrace"),
    ] {
        let title = format!("Create View of Specification: Traceability matrix {with}");
        let (_, view) = model.create(package, &title);
        assert_eq!(view, format!("Kettle::{name}"));
        let (_, _, cells) = matrix(&mut model, &view);
        assert!(cells > 0, "{name}");
    }
}

#[test]
fn a_requirement_and_a_concern_get_a_view_of_their_own() {
    let (mut model, _stdlib, _root) = Model::open(TRACED, json!([]));
    assert_eq!(
        model.titles("cool"),
        ["Create View of cool: General View of the requirement"]
    );
    // A framed concern is shown with the requirement that frames it.
    assert_eq!(
        model.titles("safety :"),
        ["Create View of cool: General View of the requirement"]
    );
    let (inserted, view) = model.create(
        "Safety",
        "Create View of Safety: General View of the concern",
    );
    assert_eq!(
        inserted,
        concat!(
            "        view safetyView : StandardViewDefinitions::GeneralView {\n",
            "            expose Safety::**;\n",
            "        }\n",
        )
    );
    assert!(model.node_names(&view).contains(&"Safety".to_owned()));
}

/// A requirement in another one is not a member of its package: the matrix exposes all it holds.
#[test]
fn a_traceability_matrix_reaches_what_is_nested_in_a_member() {
    let text = "package Pump {
    package Needs {
        requirement delivery;
    }
    package Specification {
        requirement hydraulic {
            requirement rate;
        }
        dependency from hydraulic::rate to Needs::delivery;
    }
}
";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let (inserted, view) = model.create(
        "Specification {",
        "Create View of Specification: Traceability matrix with Needs",
    );
    assert!(
        inserted.contains("expose Specification::**;\n        expose Needs::*;"),
        "{inserted}"
    );
    let (rows, columns, cells) = matrix(&mut model, &view);
    assert_eq!(
        (rows, columns),
        (
            vec!["hydraulic".to_owned(), "rate".to_owned()],
            vec!["delivery".to_owned()]
        )
    );
    assert_eq!(cells, 1);

    // The objective of a use case frames a concern for it: the use case is the row, and not one
    // `objective` for each use case.
    let text = "package Pump {
    package Concerns {
        concern def Dryness;
    }
    package Uses {
        use case def Refill {
            objective {
                frame concern dryness : Concerns::Dryness;
            }
        }
        use case def Drain :> Refill;
    }
}
";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let (inserted, view) = model.create(
        "Uses {",
        "Create View of Uses: Traceability matrix with Concerns",
    );
    assert!(inserted.contains("expose Uses::*;"), "{inserted}");
    assert_eq!(
        matrix(&mut model, &view),
        (
            vec!["Refill".to_owned(), "Drain".to_owned()],
            vec!["Dryness".to_owned()],
            2
        )
    );
}

const TRACE_MODEL: &str = "package Kettle {
    concern def Safety;
    requirement <'R-1'> shutOff {
        doc /* The kettle shall switch off at 100 °C. */
        frame concern safety : Safety;
    }
    action boil { action heat; }
    part def Base { perform boil; }
    part base : Base;
    part spare;
    part switch;
    allocate base to switch;
    satisfy shutOff by boil;
    dependency from spare to boil;
}
";

/// What `sysmvp/traceScope` says of the element named `name`, with the digest it says it for.
fn trace_scope(model: &mut Model, name: &str) -> (serde_json::Value, serde_json::Value) {
    let arguments = model
        .actions(name)
        .into_iter()
        .find_map(|action| {
            let title = action["title"].as_str()?;
            title
                .ends_with(TRACE)
                .then(|| action["command"]["arguments"].clone())
        })
        .unwrap_or_else(|| panic!("a traceability view of {name}"));
    let response = model.session.request(
        "sysmvp/traceScope",
        json!({ "modelUri": arguments[0], "at": { "by": "element", "token": arguments[1] } }),
    );
    let result = &response["result"];
    (result["scope"].clone(), result["modelDigest"].clone())
}

fn trace_view(
    model: &mut Model,
    subject: &str,
    choice: serde_json::Value,
) -> (serde_json::Value, Option<String>) {
    let (scope, digest) = trace_scope(model, subject);
    let mut params = json!({
        "modelUri": model.uri, "modelDigest": digest, "token": scope["element"]["token"],
        "name": "", "why": { "show": "everything" }, "how": { "show": "everything" },
        "related": false, "compartments": false,
    });
    for (key, value) in choice.as_object().unwrap() {
        params[key] = value.clone();
    }
    let (response, edit) = model
        .session
        .request_with_workspace_edit("sysmvp/traceView", params);
    let inserted = edit.map(|edit| {
        edit["documentChanges"][0]["edits"][0]["newText"]
            .as_str()
            .unwrap()
            .to_owned()
    });
    (response, inserted)
}

#[test]
fn a_traceability_view_exposes_what_is_chosen_of_each_side() {
    let (mut model, _stdlib, _root) = Model::open(TRACE_MODEL, json!([]));
    let (scope, _) = trace_scope(&mut model, "boil");
    assert_eq!(scope["viewName"], "boilTraceability");
    let reach = scope["reach"].as_array().unwrap();
    let mut levels = reach
        .iter()
        .map(|reach| {
            (
                reach["why"].as_u64(),
                reach["how"].as_u64(),
                reach["related"].as_bool().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    levels.sort();
    assert_eq!(
        levels,
        [
            // `spare` depends on it.
            (None, None, true),
            // `heat` and `base`, which performs it by its definition.
            (None, Some(1), false),
            (None, Some(1), false),
            // `switch`, which `base` is allocated to.
            (None, Some(2), false),
            // `shutOff`, then the concern it frames.
            (Some(1), None, false),
            (Some(2), None, false),
        ]
    );

    let (response, inserted) = trace_view(
        &mut model,
        "boil",
        json!({ "how": { "show": "levels", "count": 1 }, "related": true }),
    );
    assert_eq!(response["result"]["view"], "Kettle::boilTraceability");
    let inserted = inserted.expect("an insertion");
    assert_eq!(
        inserted,
        concat!(
            "    view boilTraceability : StandardViewDefinitions::GeneralView {\n",
            "        doc /* Traceability of boil. Why: everything. How: 1 level. Related: shown. */\n",
            "        expose boil;\n",
            "        expose shutOff;\n",
            "        expose shutOff::safety;\n",
            "        expose boil::heat;\n",
            "        expose base;\n",
            "        expose spare;\n",
            "        render Views::asTreeDiagram {\n",
            "            attribute showCompartments = false;\n",
            "        }\n",
            "    }\n",
        )
    );

    let place = "    part def Base";
    model.text = TRACE_MODEL.replace(place, &format!("{inserted}{place}"));
    model.version += 1;
    model
        .session
        .did_change_full(&model.uri, &model.text, model.version);
    model.session.wait_for_publications(&[&model.uri]);
    let names = model.node_names("Kettle::boilTraceability");
    for name in ["boil", "shutOff", "safety", "heat", "base", "spare"] {
        assert!(names.iter().any(|node| node == name), "{name} in {names:?}");
    }
    assert!(!names.iter().any(|node| node == "switch"), "{names:?}");
    // The next view of it takes another name.
    assert_eq!(
        trace_scope(&mut model, "boil").0["viewName"],
        "boilTraceability2"
    );
}

#[test]
fn a_view_of_a_trace_is_offered_where_there_is_one() {
    let (mut model, _stdlib, _root) = Model::open(TRACE_MODEL, json!([]));
    for (at, subject) in [
        ("boil", Some("boil")),
        ("heat", Some("heat")),
        ("safety", Some("safety")),
        ("spare", Some("spare")),
        // The type of a usage is part of its declaration.
        ("Base;", Some("base")),
        ("Kettle", None),
    ] {
        assert_eq!(model.traced(at).as_deref(), subject, "on {at}");
    }
    // The light bulb asks on every cursor move, and following a trace is not for that.
    let titles = model.titles_at("action boil", "boil", true);
    assert_eq!(titles, ["Create View of boil: Action Flow View"]);
}

#[test]
fn a_traceability_view_takes_any_name_that_is_free() {
    let (mut model, _stdlib, _root) = Model::open(TRACE_MODEL, json!([]));
    for (name, declared) in [
        ("why boil", "view 'why boil' :"),
        ("'why boil'", "view 'why boil' :"),
        ("view", "view 'view' :"),
        ("Boil's", "view 'Boil\\'s' :"),
        ("trace_1", "view trace_1 :"),
        // A basic name has only ASCII letters (KerML 8.2.2.3).
        ("robô", "view 'robô' :"),
    ] {
        let (response, inserted) = trace_view(&mut model, "boil", json!({ "name": name }));
        let inserted = inserted.unwrap_or_else(|| panic!("{name}: {response}"));
        assert!(inserted.contains(declared), "{name}: {inserted}");
    }
    // `Kettle` is the package around it: the view would hide it from its own `expose`.
    for name in ["spare", "Kettle"] {
        let (taken, edit) = trace_view(&mut model, "boil", json!({ "name": name }));
        assert!(edit.is_none(), "{name}");
        assert!(
            taken["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("name")),
            "{taken}"
        );
    }
    // A view of the element alone shows no trace.
    let nothing = json!({ "show": "nothing" });
    let (empty, edit) = trace_view(
        &mut model,
        "boil",
        json!({ "why": nothing, "how": nothing }),
    );
    assert!(edit.is_none());
    assert!(empty["error"].is_object(), "{empty}");
    // A choice made from an older model is not written.
    let (stale, edit) = trace_view(&mut model, "boil", json!({ "modelDigest": "older" }));
    assert!(edit.is_none());
    assert_eq!(stale["error"]["code"], -32801, "{stale}");
}

#[test]
fn a_traceability_view_names_its_elements_past_what_hides_them() {
    let text = "package Shop {
    package Views { part marker; }
    package Needs { requirement fast; }
    package Design {
        part till;
        package Needs { requirement other; }
        package Shop { part other; }
    }
    satisfy Needs::fast by Design::till;
}
";
    let (mut model, _stdlib, _root) = Model::open(text, json!([]));
    let (response, inserted) = trace_view(&mut model, "till", json!({}));
    let inserted = inserted.unwrap_or_else(|| panic!("{response}"));
    for part in [
        "expose $::Shop::Needs::fast;",
        "render $::Views::asTreeDiagram {",
    ] {
        assert!(inserted.contains(part), "{part}: {inserted}");
    }
}
