use std::path::Path;

use serde_json::{json, Value};

use super::harness::TestSession;

const MODEL: &str = "part loose;
package Kettle {
    private import Interfaces::*;
    doc /* A kettle. */
    /* Another
     * comment. */
    attribute def Mass;
    item def Water;
    port def Spout { out item water : Water; }
    part def Jug {
        attribute mass : Mass;
        port spout : Spout;
        port inlet : ~Spout;
    }
    part <'K-1'> kettle {
        part jug : Jug;
        part 'base plate' : Jug;
        part light : Jug :> jug { :>> mass; }
        ref part user;
        connect jug.spout to 'base plate'.inlet;
        message pouring from jug to light;
        flow of Water from jug.spout.water to 'base plate'.inlet.water;
        perform action boil { action heat; then action stop; }
        perform pour;
    }
    action pour;
    requirement <'R-1'> quick {
        subject s : Jug;
        require constraint { true }
    }
    satisfy quick by kettle.jug;
    allocate pour to kettle;
    use case serve { actor person; }
    enum def Mode { off; on; }
    state def Working { entry; then idle; state idle; transition first idle then idle; }
    view shape { expose kettle; }
    dependency from kettle to pour;
}
";

fn result(response: Value) -> Value {
    assert!(response.get("error").is_none(), "{response}");
    response["result"].clone()
}

/// What a tree is asked to list.
#[derive(Clone, Copy)]
struct Shown {
    everything: bool,
    kinds: &'static [&'static str],
}

impl From<bool> for Shown {
    fn from(everything: bool) -> Self {
        let kinds = &[];
        Self { everything, kinds }
    }
}

fn content(shown: impl Into<Shown>) -> Value {
    let Shown { everything, kinds } = shown.into();
    json!({ "everything": everything, "kinds": kinds })
}

fn tree(session: &mut TestSession, everything: impl Into<Shown>) -> Value {
    result(session.request(
        "sysmvp/modelTree",
        json!({ "content": content(everything) }),
    ))
}

fn rows(
    session: &mut TestSession,
    project: &Value,
    below: Value,
    everything: impl Into<Shown>,
) -> Vec<Value> {
    let answer = result(session.request(
        "sysmvp/modelTreeRows",
        json!({ "projectUri": project["projectUri"], "below": below, "content": content(everything) }),
    ));
    assert_eq!(answer["modelDigest"], project["modelDigest"]);
    answer["rows"].as_array().expect("rows").clone()
}

fn members(
    session: &mut TestSession,
    project: &Value,
    row: &Value,
    everything: impl Into<Shown>,
) -> Vec<Value> {
    let everything = everything.into();
    let below = json!({ "node": "element", "token": row["token"] });
    let members = rows(session, project, below, everything);
    assert_eq!(row["hasMembers"], !members.is_empty(), "{row}");
    members
}

/// One line for each row of a level and of every level below it.
fn outline(
    session: &mut TestSession,
    project: &Value,
    level: &[Value],
    everything: impl Into<Shown>,
    depth: usize,
) -> String {
    let everything = everything.into();
    let mut text = String::new();
    for row in level {
        let source = source_at(row);
        text += &"  ".repeat(depth);
        text += &format!(
            "{} {}",
            row["kind"].as_str().unwrap(),
            row["label"].as_str().unwrap()
        );
        for (key, mark) in [
            ("detail", "| "),
            ("shortName", "# "),
            ("role", "@"),
            ("view", "view "),
        ] {
            if let Some(value) = row[key].as_str() {
                text += &format!(" {mark}{value}");
            }
        }
        for name in row["types"].as_array().unwrap() {
            text += &format!(" : {}", name.as_str().unwrap());
        }
        if row["isMessage"] == true {
            text += " message";
        }
        if row["isReference"] == true {
            text += " ref";
        }
        text += &format!(" -> {source}\n");
        let below = members(session, project, row, everything);
        text += &outline(session, project, &below, everything, depth + 1);
    }
    text
}

/// The start of the source a row opens.
fn source_at(row: &Value) -> String {
    let range = &row["source"]["range"];
    let line = MODEL
        .lines()
        .nth(range[0].as_u64().unwrap() as usize)
        .unwrap();
    line.chars()
        .skip(range[1].as_u64().unwrap() as usize)
        .take(12)
        .collect()
}

const DECLARATIONS: &str = "\
PartUsage loose -> loose;
Package Kettle -> Kettle {
  AttributeDefinition Mass -> Mass;
  ItemDefinition Water -> Water;
  PortDefinition Spout -> Spout { out\u{20}
    ItemUsage water : Water -> water : Wate
  PartDefinition Jug -> Jug {
    AttributeUsage mass : Mass -> mass : Mass;
    PortUsage spout : Spout -> spout : Spou
    PortUsage inlet : ~Spout -> inlet : ~Spo
  PartUsage kettle # K-1 -> kettle {
    PartUsage jug : Jug -> jug : Jug;
    PartUsage base plate : Jug -> base plate'\u{20}
    PartUsage light : Jug -> light : Jug\u{20}
      AttributeUsage mass -> :>> mass; }
    PartUsage user ref -> user;
    ConnectionUsage jug.spout to 'base plate'.inlet -> connect jug.
    FlowConnectionUsage pouring message -> pouring from
    FlowConnectionUsage Water | jug.spout.water to 'base plate'.inlet.water -> flow of Wate
    PerformActionUsage boil -> boil { actio
      ActionUsage heat -> heat; then a
      ActionUsage stop -> stop; }
    PerformActionUsage pour -> perform pour
  ActionUsage pour -> pour;
  RequirementUsage quick # R-1 -> quick {
    ReferenceUsage s @subject : Jug -> s : Jug;
    ConstraintUsage require constraint @requirement -> require cons
  SatisfyRequirementUsage satisfy quick | by kettle.jug -> satisfy quic
  AllocationUsage pour to kettle -> allocate pou
  UseCaseUsage serve -> serve { acto
    PartUsage person @actor -> person; }
  EnumerationDefinition Mode -> Mode { off;\u{20}
    EnumerationUsage off @variant -> off; on; }
    EnumerationUsage on @variant -> on; }
  StateDefinition Working -> Working { en
    StateUsage idle -> idle; transi
    TransitionUsage first idle then idle -> transition f
  ViewUsage shape view Kettle::shape -> shape { expo
  Dependency kettle to pour -> dependency f
";

/// What the filter adds.
const SUPPORT: &str = "\
\u{20} Import Interfaces::* -> private impo
  Documentation A kettle. -> doc /* A ket
  Comment Another comment. -> /* Another
    ActionUsage entry @entry -> entry; then\u{20}
    SuccessionAsUsage then idle -> then idle; s
    Expose expose kettle -> expose kettl
";

#[test]
fn a_tree_lists_what_each_element_declares() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/kettle.sysml";
    session.did_open(uri, MODEL, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let mut read = |everything| {
        let answer = tree(&mut session, everything);
        let project = &answer["projects"][0];
        assert_eq!(answer["projects"].as_array().unwrap().len(), 1);
        assert_eq!(project["hasLibraries"], false);
        outline(
            &mut session,
            project,
            project["rows"].as_array().unwrap(),
            everything,
            0,
        )
    };
    assert_eq!(read(false), DECLARATIONS);
    let declared: Vec<_> = DECLARATIONS.lines().collect();
    let everything = read(true);
    let (kept, added): (Vec<_>, Vec<_>) =
        everything.lines().partition(|line| declared.contains(line));
    assert_eq!(kept, declared);
    assert_eq!(added, SUPPORT.lines().collect::<Vec<_>>());
}

/// The labels of what the package `P` of `text` lists, and of two levels below each.
fn labels_of(text: &str, everything: bool) -> Vec<String> {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/p.sysml";
    session.did_open(uri, text, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let project = tree(&mut session, everything)["projects"][0].clone();
    let mut labels = Vec::new();
    for row in members(&mut session, &project, &project["rows"][0], everything) {
        let mark = |row: &Value| {
            let mark = if row["isMessage"] == true {
                "message "
            } else {
                ""
            };
            format!("{mark}{}", row["label"].as_str().unwrap())
        };
        labels.push(mark(&row));
        for member in members(&mut session, &project, &row, everything) {
            labels.push(format!("  {}", mark(&member)));
            for part in members(&mut session, &project, &member, everything) {
                labels.push(format!("    {}", mark(&part)));
                assert_eq!(part["hasMembers"], false, "{part}");
            }
        }
    }
    labels
}

#[test]
fn only_an_empty_subaction_of_a_state_is_hidden() {
    let text = "package P {
        action def Boil;
        action make {
            action : Boil;
            action : Boil { doc /* heats */ }
            action;
        }
        state plain { entry; do; exit; }
        state typed { entry action : Boil; do action : Missing; exit action {} }
        state moving {
            state a;
            state b;
            transition first a accept s : Boil if true do action : Boil then b;
            transition first a accept t when true then b;
        }
    }";
    let shown = [
        "Boil",
        "make",
        "  action : Boil",
        "  action : Boil",
        "  action",
        "plain",
        "typed",
        "  entry action : Boil",
        "  do action : Missing",
        "  exit action",
        "moving",
        "  a",
        "  b",
        "  first a accept s : Boil if true do action : Boil then b",
        "    s",
        "  first a accept t when true then b",
        "    t",
    ];
    assert_eq!(labels_of(text, false), shown);
    let everything = labels_of(text, true);
    let hidden: Vec<_> = everything
        .iter()
        .filter(|label| !shown.contains(&label.as_str()))
        .collect();
    assert_eq!(hidden, ["    heats", "  entry", "  do", "  exit"]);
}

#[test]
fn a_message_is_a_flow_declared_with_its_keyword() {
    let text = "package P {
        part a;
        part b;
        metadata def 'message';
        message from a to b;
        #'message' message warn;
        flow from a to b;
        #'message' flow from a to b;
        succession flow from a to b;
        flow 'message' from a to b;
    }";
    assert_eq!(
        labels_of(text, false)[3..],
        [
            "message a to b",
            "message warn",
            "a to b",
            "a to b",
            "a to b",
            "message"
        ]
    );
}

#[test]
fn a_tree_follows_the_model() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/kettle.sysml";
    session.did_open(uri, MODEL, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let before = tree(&mut session, false)["projects"][0].clone();

    // Nothing but the places changed, and a row opens its place.
    session.did_change_full(uri, &format!("\n{MODEL}"), 2);
    session.wait_for_diagnostics_version(uri, 2);
    let after = tree(&mut session, false)["projects"][0].clone();
    assert_ne!(after["modelDigest"], before["modelDigest"]);
    assert_eq!(after["rows"][1]["token"], before["rows"][1]["token"]);
    assert_eq!(after["rows"][1]["source"]["range"], json!([2, 8, 2, 14]));

    // An element that is gone declares nothing.
    session.did_change_full(uri, "package Other;", 3);
    session.wait_for_diagnostics_version(uri, 3);
    let project = tree(&mut session, false)["projects"][0].clone();
    let below = json!({ "node": "element", "token": before["rows"][1]["token"] });
    assert_eq!(
        rows(&mut session, &project, below, false),
        Vec::<Value>::new()
    );
}

fn path(
    session: &mut TestSession,
    uri: &str,
    at: (u64, u64),
    everything: impl Into<Shown>,
) -> Value {
    let (line, character) = at;
    result(session.request(
        "sysmvp/modelTreePath",
        json!({ "modelUri": uri, "line": line, "character": character, "content": content(everything) }),
    ))["path"]
        .clone()
}

/// The rows of a level and of every level below it, each after those it is below.
fn paths(
    session: &mut TestSession,
    project: &Value,
    above: &[Value],
    level: &[Value],
    everything: impl Into<Shown>,
) -> Vec<Vec<Value>> {
    let everything = everything.into();
    let mut all = Vec::new();
    for row in level {
        let path = [above, std::slice::from_ref(row)].concat();
        let below = members(session, project, row, everything);
        all.extend(paths(session, project, &path, &below, everything));
        all.push(path);
    }
    all
}

#[test]
fn the_place_a_row_opens_leads_back_to_it() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/kettle.sysml";
    session.did_open(uri, MODEL, 1);
    session.wait_for_diagnostics_version(uri, 1);
    for everything in [false, true] {
        let project = tree(&mut session, everything)["projects"][0].clone();
        let top = project["rows"].as_array().unwrap().clone();
        let all = paths(&mut session, &project, &[], &top, everything);
        assert!(all.len() > 30);
        for expected in all {
            let row = expected.last().unwrap();
            let range = &row["source"]["range"];
            // The cursor goes to the end of a name, and to the start of a declaration without one.
            let end = if row["isNamed"] == true { 2 } else { 0 };
            let at = (
                range[end].as_u64().unwrap(),
                range[end + 1].as_u64().unwrap(),
            );
            let found = path(&mut session, uri, at, everything);
            assert_eq!(found["projectUri"], project["projectUri"]);
            assert_eq!(found["isLibrary"], false);
            assert_eq!(found["rows"], json!(expected), "{at:?}");
        }
    }

    let mut labels = |place: &str, everything| {
        let (line, text) = MODEL
            .lines()
            .enumerate()
            .find(|(_, text)| text.contains(place))
            .unwrap();
        let at = (line as u64, text.find(place).unwrap() as u64);
        let found = path(&mut session, uri, at, everything);
        let rows = found["rows"].as_array().cloned().unwrap_or_default();
        rows.iter()
            .map(|row| row["label"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    // What the tree does not list leads to the nearest row above it.
    assert_eq!(labels("Interfaces::*", false), ["Kettle"]);
    assert_eq!(labels("Interfaces::*", true), ["Kettle", "Interfaces::*"]);
    assert_eq!(labels("then idle;", false), ["Kettle", "Working"]);
    assert_eq!(
        labels("'base plate'.inlet.water", false),
        ["Kettle", "kettle", "Water"]
    );
    let nowhere = path(
        &mut session,
        uri,
        (MODEL.lines().count() as u64 + 3, 0),
        true,
    );
    assert_eq!(nowhere, Value::Null);
    let unknown = path(&mut session, "file:///c:/elsewhere.sysml", (0, 0), true);
    assert_eq!(unknown, Value::Null);
}

#[test]
fn each_project_has_its_own_tree_and_libraries() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().canonicalize().unwrap();
    let library = tempfile::tempdir().unwrap();
    // The transition and what it accepts are declared at one place.
    let scalars = "library package Scalars { attribute def Real; item def Ping; state def Mode { \
         state one; state two; transition signed first one accept sign : Ping then two; } }";
    std::fs::write(library.path().join("Scalars.sysml"), scalars).unwrap();
    let config = format!("library_paths = {}", json!([library.path()]));
    std::fs::write(root.join("sysmvp.toml"), &config).unwrap();
    for (name, files) in [
        (
            "first",
            &[
                ("a.sysml", "package Same { part def A; }"),
                ("b.sysml", "private import Scalars::*; package Same;"),
            ][..],
        ),
        (
            "second",
            &[("c.sysml", "private import Scalars::*; package Other;")][..],
        ),
    ] {
        let project = root.join(name);
        std::fs::create_dir(&project).unwrap();
        let manifest = json!({ "name": name, "version": "1.0.0", "usage": [] });
        std::fs::write(project.join(".project.json"), manifest.to_string()).unwrap();
        std::fs::write(project.join("sysmvp.toml"), &config).unwrap();
        for (file, text) in files {
            std::fs::write(project.join(file), text).unwrap();
        }
    }
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_with_root("model_tree", &url::Url::from_directory_path(&root).unwrap());
    session.barrier();
    let answer = tree(&mut session, false);
    let projects = answer["projects"].as_array().unwrap();
    let shown = |project: &Value| {
        let files = project["rows"].as_array().unwrap().iter().map(|row| {
            let uri = row["source"]["uri"].as_str().unwrap();
            format!(
                "{} {}",
                row["label"].as_str().unwrap(),
                uri.rsplit('/').next().unwrap()
            )
        });
        files.collect::<Vec<_>>()
    };
    // The folder of both projects holds no model, and packages of one name stay apart.
    assert_eq!(projects.len(), 2, "{answer}");
    assert_eq!(shown(&projects[0]), ["Same a.sysml", "Same b.sysml"]);
    assert_eq!(shown(&projects[1]), ["Other c.sysml"]);
    let second = &projects[1];
    assert_eq!(second["hasLibraries"], true);
    let libraries = rows(&mut session, second, json!({ "node": "libraries" }), false);
    assert_eq!(
        shown(&json!({ "rows": libraries })),
        ["Scalars Scalars.sysml"]
    );
    let members = members(&mut session, second, &libraries[0], false);
    assert_eq!(members[0]["label"], "Real");

    // Both projects read the library, and the client says which one it came from.
    let uri = members[0]["source"]["uri"].as_str().unwrap();
    for project in projects {
        let params = json!({ "modelUri": uri, "projectUri": project["projectUri"], "line": 0,
            "character": scalars.find("Real").unwrap(), "content": content(false) });
        let found = result(session.request("sysmvp/modelTreePath", params))["path"].clone();
        assert_eq!(found["projectUri"], project["projectUri"]);
        assert_eq!(found["isLibrary"], true);
        assert_eq!(found["rows"][1]["label"], "Real");
    }
    // A search finds it once, after what the projects declare.
    let found = result(session.request(
        "sysmvp/modelTreeSearch",
        json!({ "query": "a", "content": content(false) }),
    ));
    let labels = found["matches"].as_array().unwrap().iter().map(|found| {
        let rows = found["rows"].as_array().unwrap();
        (&rows[rows.len() - 1]["label"], &found["isLibrary"])
    });
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [
            (&json!("A"), &json!(false)),
            (&json!("Same"), &json!(false)),
            (&json!("Same"), &json!(false)),
            (&json!("Scalars"), &json!(true)),
            (&json!("Real"), &json!(true)),
        ]
    );
    assert_eq!(found["total"], 5);
    let (labels, total) = search(&mut session, "sign", false);
    assert_eq!(total, 2, "{labels:?}");
    // Without one it is a project the tree shows, and not the folder of both.
    session.did_open(uri, scalars, 1);
    session.barrier();
    let params = json!({ "modelUri": uri, "line": 0, "character": 0, "content": content(false) });
    let found = result(session.request("sysmvp/modelTreePath", params))["path"].clone();
    assert_eq!(found["projectUri"], projects[0]["projectUri"]);
}

#[test]
fn a_project_is_listed_for_its_files_and_not_for_its_rows() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().canonicalize().unwrap();
    for (name, config, text) in [
        ("broken", "library_paths = 1", "package Lost;"),
        ("imports", "", "private import Other::*;"),
        ("named", "", "package Named;"),
    ] {
        let project = root.join(name);
        std::fs::create_dir(&project).unwrap();
        let manifest = json!({ "name": name, "version": "1.0.0", "usage": [] });
        std::fs::write(project.join(".project.json"), manifest.to_string()).unwrap();
        std::fs::write(project.join("sysmvp.toml"), config).unwrap();
        std::fs::write(project.join("a.sysml"), text).unwrap();
    }
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_with_root("model_tree", &url::Url::from_directory_path(&root).unwrap());
    session.barrier();
    for everything in [false, true] {
        let answer = tree(&mut session, everything);
        let projects = answer["projects"].as_array().unwrap();
        let listed: Vec<_> = projects
            .iter()
            .map(|project| {
                let uri = project["projectUri"].as_str().unwrap();
                (
                    uri.trim_end_matches('/').rsplit('/').next().unwrap(),
                    project["rows"].as_array().unwrap().len(),
                )
            })
            .collect();
        assert_eq!(
            listed,
            [("imports", usize::from(everything)), ("named", 1)],
            "{answer}"
        );
        let problems = answer["problems"].as_array().unwrap();
        assert_eq!(problems.len(), 1, "{answer}");
        assert!(
            problems[0].as_str().unwrap().contains("broken"),
            "{problems:?}"
        );
    }
}

#[test]
fn a_project_that_cannot_be_read_says_why() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().canonicalize().unwrap();
    std::fs::write(root.join("a.sysml"), "package A;").unwrap();
    std::fs::write(root.join("sysmvp.toml"), "library_paths = 1").unwrap();
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_with_root("model_tree", &url::Url::from_directory_path(&root).unwrap());
    session.barrier();
    let answer = session.request_once("sysmvp/modelTree", json!({ "content": content(false) }));
    let message = answer["error"]["message"].as_str().expect("an error");
    assert!(message.contains("sysmvp.toml"), "{message}");
}

/// The matches of a search: the path of each with its owners, and how many there are.
fn search(
    session: &mut TestSession,
    query: &str,
    everything: impl Into<Shown>,
) -> (Vec<String>, u64) {
    let params = json!({ "query": query, "content": content(everything) });
    let answer = result(session.request("sysmvp/modelTreeSearch", params));
    let matches = answer["matches"].as_array().unwrap().iter().map(|found| {
        let rows = found["rows"].as_array().unwrap().iter();
        let labels: Vec<_> = rows.map(|row| row["label"].as_str().unwrap()).collect();
        labels.join("/")
    });
    (matches.collect(), answer["total"].as_u64().unwrap())
}

#[test]
fn a_search_finds_an_element_by_its_name_its_kind_and_its_owners() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/kettle.sysml";
    session.did_open(uri, MODEL, 1);
    session.wait_for_diagnostics_version(uri, 1);
    for (query, expected) in [
        // The whole name, then its start, then its inside, whatever the letter case.
        (
            "MASS",
            &["Kettle/Mass", "Kettle/Jug/mass", "Kettle/kettle/light/mass"][..],
        ),
        ("loo", &["loose"]),
        ("ight", &["Kettle/kettle/light"]),
        // A name with spaces, as a reader says it and as the source writes it.
        (
            "base plate",
            &[
                "Kettle/kettle/base plate",
                "Kettle/kettle/jug.spout to 'base plate'.inlet",
                "Kettle/kettle/Water",
            ],
        ),
        ("'base plate' part", &["Kettle/kettle/base plate"]),
        ("<'R-1'>", &["Kettle/quick"]),
        ("k-1 kettle", &["Kettle/kettle"]),
        // The owners narrow a name, with the separator of the language or without.
        ("Jug::mass", &["Kettle/Jug/mass"]),
        ("mass light", &["Kettle/kettle/light/mass"]),
        // The kind, as the notation or the metaclass says it, and the role.
        ("port def", &["Kettle/Spout"]),
        ("satisfy", &["Kettle/satisfy quick"]),
        ("message", &["Kettle/kettle/pouring"]),
        ("actor", &["Kettle/serve/person"]),
        (
            "requirement quick",
            &["Kettle/quick", "Kettle/satisfy quick"],
        ),
        // What a statement without a name reads.
        (
            "plate'.inlet",
            &[
                "Kettle/kettle/jug.spout to 'base plate'.inlet",
                "Kettle/kettle/Water",
            ],
        ),
        // Nothing of its own, no element, no word.
        ("nowhere", &[]),
        ("kettle nowhere", &[]),
        ("  :: '' ", &[]),
        ("", &[]),
    ] {
        let (matches, total) = search(&mut session, query, false);
        assert_eq!(matches, expected, "{query}");
        assert_eq!(total, expected.len() as u64, "{query}");
    }
    // What the tree hides is not found, and is found once the tree shows it.
    assert_eq!(search(&mut session, "Another", false).1, 0);
    assert_eq!(
        search(&mut session, "Another", true).0,
        ["Kettle/Another comment."]
    );
}

#[test]
fn a_search_says_how_many_it_leaves_out_and_puts_the_best_first() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/many.sysml";
    let parts: String = (0..150).map(|n| format!("part aValve{n};\n")).collect();
    let text = format!("package P {{\n{parts}part valves;\npart valve;\n}}");
    session.did_open(uri, &text, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let (matches, total) = search(&mut session, "valve", false);
    assert_eq!(total, 152);
    assert_eq!(matches.len(), 100);
    assert_eq!(matches[..3], ["P/valve", "P/valves", "P/aValve0"]);
}

fn documentation(session: &mut TestSession, project: &Value, token: &Value) -> Value {
    let params = json!({ "projectUri": project["projectUri"], "token": token });
    result(session.request("sysmvp/modelTreeElement", params))["documentation"].clone()
}

#[test]
fn the_documentation_of_an_element_is_its_own_and_reads_without_margins() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/doc.sysml";
    let text = "package P {
    requirement def Plain { doc /* One line. */ }
    requirement typed : Plain;
    requirement def Long {
        doc //* not this */
        /*
         * The jug shall:
         *   - hold 1 l;
         *
         * and \"pour\" it.
         */
        /* A comment. */
        doc named /* Second. */
        part inner { doc /* Inner. */ }
    }
    part def Empty { doc /* */ }
    comment about Plain /* Elsewhere. */
    requirement def Starred {
        doc /* *Note*: holds water
             * at 100 C. */
        doc /*
             */
        comment /* */
    }
}";
    session.did_open(uri, text, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let project = tree(&mut session, true)["projects"][0].clone();
    let package = project["rows"][0].clone();
    let rows = members(&mut session, &project, &package, true);
    let long = "The jug shall:\n  - hold 1 l;\n\nand \"pour\" it.\n\nSecond.";
    for (row, expected) in rows.iter().zip([
        json!("One line."),
        Value::Null,
        json!(long),
        Value::Null,
        json!("Elsewhere."),
        // Only the lines after the first have a margin.
        json!("*Note*: holds water\nat 100 C."),
    ]) {
        let found = documentation(&mut session, &project, &row["token"]);
        assert_eq!(found, expected, "{row}");
    }
    assert_eq!(
        documentation(&mut session, &project, &package["token"]),
        Value::Null
    );
    // A row of the comment itself reads it whole.
    let long = members(&mut session, &project, &rows[2], true);
    assert_eq!(
        documentation(&mut session, &project, &long[1]["token"]),
        "A comment."
    );
    // One with no text has none to read, in whatever form it is written.
    let empty = members(&mut session, &project, &rows[3], true);
    let starred = members(&mut session, &project, &rows[5], true);
    assert_eq!(starred.len(), 3);
    for row in [&empty[0], &starred[1], &starred[2]] {
        let found = documentation(&mut session, &project, &row["token"]);
        assert_eq!(found, Value::Null, "{row}");
    }
    assert_eq!(
        documentation(&mut session, &project, &json!("gone")),
        Value::Null
    );
}

#[test]
fn a_tree_of_some_kinds_keeps_what_owns_them_and_what_supports_them() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/kettle.sysml";
    session.did_open(uri, MODEL, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let mut list = |everything, kinds: &'static [&'static str]| {
        let shown = Shown { everything, kinds };
        let project = tree(&mut session, shown)["projects"][0].clone();
        let top = project["rows"].as_array().unwrap().clone();
        let all = paths(&mut session, &project, &[], &top, shown);
        let mut listed: Vec<_> = all
            .iter()
            .map(|path| {
                let labels: Vec<_> = path
                    .iter()
                    .map(|row| row["label"].as_str().unwrap())
                    .collect();
                let row = path.last().unwrap();
                let is_requirement = row["kind"].as_str().unwrap().contains("Requirement");
                if kinds == ["requirements"] {
                    assert_eq!(row["isContext"], !is_requirement, "{row}");
                } else if kinds.is_empty() {
                    assert_eq!(row["isContext"], false, "{row}");
                }
                labels.join("/")
            })
            .collect();
        listed.sort();
        listed
    };
    assert_eq!(
        list(false, &["requirements"]),
        ["Kettle", "Kettle/quick", "Kettle/satisfy quick"]
    );
    assert_eq!(list(false, &["packages"]), ["Kettle"]);
    assert_eq!(
        list(false, &["people"]),
        ["Kettle", "Kettle/serve", "Kettle/serve/person"]
    );
    // A redefinition without a kind has that of what it redefines. What owns it is not chosen.
    assert_eq!(
        list(false, &["attributes"]),
        [
            "Kettle",
            "Kettle/Jug",
            "Kettle/Jug/mass",
            "Kettle/Mass",
            "Kettle/Mode",
            "Kettle/Mode/off",
            "Kettle/Mode/on",
            "Kettle/kettle",
            "Kettle/kettle/light",
            "Kettle/kettle/light/mass",
        ]
    );
    assert_eq!(
        list(false, &["views", "use-cases"]),
        ["Kettle", "Kettle/serve", "Kettle/shape"]
    );
    // Imports and comments show with what they support, and not beside it.
    assert_eq!(
        list(true, &["views"]),
        ["Kettle", "Kettle/shape", "Kettle/shape/expose kettle"]
    );
    assert!(list(true, &["packages"]).contains(&"Kettle/A kettle.".to_owned()));
    assert!(list(false, &["metadata"]).is_empty());
    // Every kind together leaves out only what has none.
    let all = list(false, &[]);
    let chosen = list(
        false,
        &[
            "packages",
            "parts",
            "items",
            "attributes",
            "ports",
            "connections",
            "flows",
            "actions",
            "states",
            "calculations",
            "requirements",
            "use-cases",
            "cases",
            "people",
            "views",
            "metadata",
        ],
    );
    let left: Vec<_> = all.iter().filter(|row| !chosen.contains(row)).collect();
    assert_eq!(left, ["Kettle/quick/s"]);

    let shown = Shown {
        everything: false,
        kinds: &["requirements"],
    };
    // The cursor and the search go by what the tree shows.
    let line = MODEL
        .lines()
        .position(|line| line.contains("port inlet"))
        .unwrap() as u64;
    assert_eq!(
        path(&mut session, uri, (line, 14), shown)["rows"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(search(&mut session, "spout", shown).1, 0);
    assert_eq!(search(&mut session, "quick", shown).1, 2);
}

#[test]
fn metadata_shows_where_it_is_declared_and_where_it_is_applied() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/metadata.sysml";
    let text = "package P {
    metadata def Safety;
    metadata def Status { attribute level; }
    part engine {
        doc /* Hot. */
        @Safety;
        @Status { level = 1; }
        metadata marked : Safety;
        part valve { metadata Safety; }
    }
    #Safety part jug;
    part lid;
}";
    session.did_open(uri, text, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let mut list = |everything, kinds: &'static [&'static str]| {
        let shown = Shown { everything, kinds };
        let project = tree(&mut session, shown)["projects"][0].clone();
        let top = project["rows"].as_array().unwrap().clone();
        paths(&mut session, &project, &[], &top, shown)
            .iter()
            .map(|path| {
                let row = path.last().unwrap();
                let start = row["extent"].as_array().unwrap();
                let line = text.lines().nth(start[0].as_u64().unwrap() as usize);
                let from = start[1].as_u64().unwrap() as usize;
                let text = line.unwrap()[from..].trim_end_matches([' ', '{', ';']);
                format!(
                    "{}{text}",
                    if row["isContext"] == true {
                        "(in) "
                    } else {
                        ""
                    }
                )
            })
            .collect::<Vec<_>>()
    };
    // What owns a row comes after it.
    let applied = [
        "metadata def Safety",
        "metadata def Status { attribute level; }",
        "@Safety",
        "@Status { level = 1; }",
        "metadata marked : Safety",
        "metadata Safety; }",
        "(in) part valve { metadata Safety; }",
        "(in) part engine",
        "#Safety part jug",
        "(in) #Safety part jug",
        "(in) package P",
    ];
    assert_eq!(list(false, &["metadata"]), applied);
    // Everything adds the documentation and imports of what is chosen, and here it has none.
    assert_eq!(list(true, &["metadata"]), applied);
    // Another kind has them only when asked for everything.
    assert!(!list(false, &["parts"]).iter().any(|row| row == "@Safety"));
    assert!(list(true, &["parts"]).iter().any(|row| row == "@Safety"));
    assert!(!list(false, &[]).iter().any(|row| row == "@Safety"));
}

#[test]
fn a_project_says_what_its_files_declare_whatever_the_filter() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    for (name, text) in [
        (
            "a",
            "import Q::*;\npackage P { requirement def R; }\npackage Q { part jug; }",
        ),
        ("b", "part loose;"),
        ("c", "package {{{"),
    ] {
        let uri = format!("file:///c:/sysmvp-lsp-tests/{name}.sysml");
        session.did_open(&uri, text, 1);
        session.wait_for_diagnostics_version(&uri, 1);
    }
    let mut files = |everything, kinds| {
        let project = tree(&mut session, Shown { everything, kinds })["projects"][0].clone();
        let files = project["files"].as_array().unwrap().clone();
        assert_eq!(files.len(), 3, "{project}");
        let uri = project["rows"][0]["source"]["uri"].clone();
        assert_eq!(files[0]["uri"], uri, "{project}");
        (
            project["rows"].as_array().unwrap().len(),
            files[0]["starts"].clone(),
        )
    };
    let rows = json!([[1, 0], [2, 0]]);
    assert_eq!(files(false, &["requirements"]), (1, rows.clone()));
    assert_eq!(files(true, &["requirements"]), (1, rows.clone()));
    assert_eq!(files(false, &[]).1, rows);
    assert_eq!(files(true, &[]).1, json!([[0, 0], [1, 0], [2, 0]]));
}

#[test]
fn a_row_says_how_far_its_declaration_goes_and_how_to_refer_to_it() {
    let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_NO_STDLIB", Path::new("1"))]);
    session.initialize_default("model_tree");
    let uri = "file:///c:/sysmvp-lsp-tests/names.sysml";
    let text = "package 'Hot Things' {
    part def Jug {
        part <L> lid; part same; part same;
    }
    part a : Jug; part b : Jug;
    connect a to b;
}";
    session.did_open(uri, text, 1);
    session.wait_for_diagnostics_version(uri, 1);
    let project = tree(&mut session, false)["projects"][0].clone();
    let package = project["rows"][0].clone();
    assert_eq!(package["extent"], json!([0, 0, 6, 1]));
    let rows = members(&mut session, &project, &package, false);
    assert_eq!(rows[0]["extent"], json!([1, 4, 3, 5]));
    let parts = members(&mut session, &project, &rows[0], false);
    for (row, expected) in [
        (&package, json!("'Hot Things'")),
        (&rows[0], json!("'Hot Things'::Jug")),
        (&parts[0], json!("'Hot Things'::Jug::lid")),
        // Two elements share the name, and the connection has none.
        (&parts[2], Value::Null),
        (&rows[3], Value::Null),
    ] {
        let params = json!({ "projectUri": project["projectUri"], "token": row["token"] });
        let answer = result(session.request("sysmvp/modelTreeElement", params));
        assert_eq!(answer["qualifiedName"], expected, "{row}");
    }
}
