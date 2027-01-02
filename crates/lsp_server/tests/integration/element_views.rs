//! What the Model tree asks about an element and the views: which ones draw it
//! (`sysmvp/elementViews`), and to add it to one (`sysmvp/modelEdit` with `exposeToken`).

use serde_json::{json, Value};

use super::diagram_views::{open_table_session, refusal_code, standard_library_fixture};
use super::harness::TestSession;

const EDIT: &str = "sysmvp/modelEdit";

struct Model {
    session: TestSession,
    uri: String,
    digest: Value,
    views: Vec<Value>,
    _folders: [tempfile::TempDir; 2],
}

impl Model {
    fn open(text: &str) -> Self {
        let stdlib = tempfile::tempdir().expect("standard-library fixture");
        standard_library_fixture(stdlib.path());
        std::fs::write(
            stdlib
                .path()
                .join("SysML_Systems_Library-2.0.0/Views.sysml"),
            "standard library package Views { rendering asElementTable; }",
        )
        .expect("table rendering definition");
        std::fs::write(
            stdlib
                .path()
                .join("SysML_Systems_Library-2.0.0/SysML.sysml"),
            "standard library package SysML { metadata def PartUsage; metadata def PartDefinition; }",
        )
        .expect("reflective metadata");
        let root = tempfile::tempdir().expect("model workspace");
        let path = root.path().join("Vehicle.sysml");
        let (mut session, uri) = open_table_session(stdlib.path(), &path, text, 1);
        let catalog = session.request("sysmvp/diagramViews", json!({ "modelUri": uri }));
        Self {
            session,
            uri,
            digest: catalog["result"]["modelDigest"].clone(),
            views: catalog["result"]["views"].as_array().unwrap().clone(),
            _folders: [stdlib, root],
        }
    }

    fn handle(&self, name: &str) -> Value {
        let view = self.views.iter().find(|view| view["name"] == name);
        view.unwrap_or_else(|| panic!("no view {name}"))["handle"].clone()
    }

    /// The project as the Model tree names it.
    fn project(&mut self) -> Value {
        let content = json!({ "everything": false, "kinds": [] });
        let tree = self
            .session
            .request("sysmvp/modelTree", json!({ "content": content }));
        tree["result"]["projects"][0]["projectUri"].clone()
    }

    /// The token of the row that the Model tree has at the first place where `text` is declared.
    fn token(&mut self, line: usize, character: usize) -> Value {
        let found = self.session.request(
            "sysmvp/modelTreePath",
            json!({
                "modelUri": self.uri, "line": line, "character": character,
                "content": { "everything": true, "kinds": [] },
            }),
        );
        let rows = found["result"]["path"]["rows"].as_array();
        rows.and_then(|rows| rows.last())
            .unwrap_or_else(|| panic!("no row at {line}:{character}: {found}"))["token"]
            .clone()
    }

    /// The views that draw the element, each with the path of names to each of its nodes.
    fn shown(&mut self, token: &Value, view: Option<&str>) -> Vec<(String, Vec<String>)> {
        let mut params = json!({ "projectUri": self.project(), "token": token });
        if let Some(view) = view {
            params["viewHandle"] = self.handle(view);
        }
        let answer = self.session.request("sysmvp/elementViews", params);
        assert_eq!(answer["result"]["modelDigest"], self.digest, "{answer}");
        let views = answer["result"]["views"].as_array().unwrap().clone();
        views
            .iter()
            .map(|choice| {
                let nodes = self.nodes(&choice["view"]["handle"]);
                let places = choice["nodes"].as_array().unwrap().iter();
                let mut places: Vec<_> = places.map(|key| place(&nodes, key)).collect();
                places.sort();
                (choice["view"]["name"].as_str().unwrap().to_string(), places)
            })
            .collect()
    }

    fn nodes(&mut self, handle: &Value) -> Vec<Value> {
        let diagram = self.session.request(
            "sysmvp/diagram",
            json!({ "modelUri": self.uri, "handle": handle, "expectedModelDigest": self.digest }),
        );
        let product = diagram["result"]["productJson"].as_str().expect("product");
        let product: Value = serde_json::from_str(product).unwrap();
        product["projection"]["nodes"].as_array().unwrap().clone()
    }

    fn add(&mut self, token: &Value, view: &str) -> (Value, Option<Value>) {
        let params = json!({
            "projectUri": self.uri, "modelDigest": self.digest, "viewHandle": self.handle(view),
            "target": { "kind": "exposeToken", "token": token }, "value": "",
        });
        self.session.request_with_workspace_edit(EDIT, params)
    }

    fn added(&mut self, token: &Value, view: &str) -> String {
        let (answer, edit) = self.add(token, view);
        assert_eq!(answer["result"], json!({ "state": "applied" }), "{answer}");
        let text = &edit.unwrap()["documentChanges"][0]["edits"][0]["newText"];
        text.as_str().unwrap().trim().to_string()
    }

    #[track_caller]
    fn refused(&mut self, token: &Value, view: &str) -> String {
        let (answer, _) = self.add(token, view);
        assert!(answer["error"].is_object(), "{view}: {answer}");
        refusal_code(&answer).to_string()
    }
}

/// `owner/…/node` by name.
fn place(nodes: &[Value], key: &Value) -> String {
    let mut node = nodes
        .iter()
        .find(|node| node["presentationKey"] == *key)
        .unwrap_or_else(|| panic!("no node {key}"));
    let mut names = vec![node["name"].as_str().unwrap_or_default()];
    while let Some(owner) = node["owner"].as_u64() {
        node = &nodes[owner as usize];
        names.insert(0, node["name"].as_str().unwrap_or_default());
    }
    names.join("/")
}

const MODEL: &str = "package Vehicle {
    part def Wheel;
    part def Car { part front : Wheel; part rear : Wheel; }
    part def Spare;
    part car : Car;
    package Parts { part def Bolt; part def Nut; }
    part { part lost; }
    part twin; part twin;
    view types : StandardViewDefinitions::GeneralView { expose Car; expose Wheel; }
    view inside : StandardViewDefinitions::InterconnectionView { expose car; }
    view parts : StandardViewDefinitions::GeneralView { expose Parts::*; }
    view oneMember : StandardViewDefinitions::GeneralView { expose Parts::Bolt; }
    view onlyParts : StandardViewDefinitions::GeneralView { expose car; filter @SysML::PartUsage; }
    view table : StandardViewDefinitions::GridView { expose Car; }
    view matrix : StandardViewDefinitions::GridView { expose Car; expose Wheel; }
    view listed : StandardViewDefinitions::GridView { expose Car; render Views::asElementTable; }
}
";

#[test]
fn an_element_names_the_views_that_draw_it() {
    let mut model = Model::open(MODEL);
    let wheel = model.token(1, 14);
    let names = |shown: Vec<(String, Vec<String>)>| -> Vec<String> {
        shown.into_iter().map(|(view, _)| view).collect()
    };
    let everywhere = model.shown(&wheel, None);
    assert_eq!(names(everywhere), ["matrix", "types"]);

    let front = model.token(2, 27);
    let inside = model.shown(&front, Some("inside"));
    assert_eq!(inside, [("inside".into(), vec!["car/front".into()])]);

    // `expose Parts::*` draws what the package has, and not the package.
    let parts = model.token(5, 14);
    let members = vec!["Bolt".to_string(), "Nut".to_string()];
    assert_eq!(model.shown(&parts, None), [("parts".into(), members)]);

    // `oneMember` exposes one member of it, and no view exposes what `Vehicle` has: neither
    // view shows the package.
    let bolt = model.token(5, 29);
    assert_eq!(
        names(model.shown(&bolt, None)),
        ["oneMember", "parts"],
        "a member is in both"
    );
    let vehicle = model.token(0, 9);
    assert_eq!(model.shown(&vehicle, None), []);

    // One view asked about, which does not draw it.
    assert_eq!(model.shown(&wheel, Some("parts")), []);
    let spare = model.token(3, 14);
    assert_eq!(model.shown(&spare, None), []);

    // An element that is gone is in no view.
    assert_eq!(model.shown(&json!("gone"), None), []);
}

#[test]
fn an_element_of_the_tree_is_added_to_a_view() {
    let mut model = Model::open(MODEL);
    let spare = model.token(3, 14);
    let front = model.token(2, 27);
    let parts = model.token(5, 14);
    assert_eq!(model.added(&spare, "types"), "expose Spare;");
    // A declared rendering says what the view is, whatever it exposes.
    assert_eq!(model.added(&spare, "listed"), "expose Spare;");
    assert_eq!(model.added(&front, "types"), "expose Car::front;");
    // A package alone is an empty folder, so its members are what is added.
    assert_eq!(model.added(&parts, "types"), "expose Parts::*;");
}

#[test]
fn an_element_that_a_view_cannot_take_is_refused_with_the_reason() {
    let mut model = Model::open(MODEL);
    let spare = model.token(3, 14);
    let car = model.token(2, 14);
    let parts = model.token(5, 14);
    let lost = model.token(6, 17);
    // The name is that of the first one (KerML `Element::qualifiedName`).
    let twin = model.token(7, 20);
    assert_eq!(model.refused(&car, "types"), "already-exposed");
    assert_eq!(model.refused(&parts, "parts"), "already-exposed");
    assert_eq!(model.refused(&spare, "onlyParts"), "filtered");
    assert_eq!(model.refused(&lost, "types"), "ambiguous");
    assert_eq!(model.refused(&twin, "types"), "ambiguous");
    // One more `expose` turns a table into a matrix, and a matrix into a table.
    assert_eq!(model.refused(&spare, "table"), "arranged-by-exposes");
    assert_eq!(model.refused(&spare, "matrix"), "arranged-by-exposes");
    assert_eq!(model.refused(&json!("gone"), "types"), "unresolved");
}
