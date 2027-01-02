//! The Columns window: what the columns of a table are and could be, and the text that declares
//! the ones a person chose.

use std::path::Path;

use serde_json::{json, Value};

use super::harness::TestSession;

/// The parts of the standard library that tables read, as the library declares them.
fn library(root: &Path) {
    let write = |directory: &str, name: &str, text: &str| {
        let directory = root.join(directory);
        std::fs::create_dir_all(&directory).expect("standard-library directory");
        std::fs::write(directory.join(name), text).expect("standard-library file");
    };
    let systems = "SysML_Systems_Library-2.0.0";
    write(
        systems,
        "StandardViewDefinitions.sysml",
        "standard library package StandardViewDefinitions { view def GridView; }",
    );
    write(
        systems,
        "Views.sysml",
        "standard library package Views {
            abstract rendering renderings { item start; }
            rendering asElementTable :> renderings { view columnView[0..*] ordered; }
        }",
    );
    write(
        systems,
        "Cases.sysml",
        "standard library package Cases {
            abstract case def Case {
                subject subj;
                ref part actors[0..*];
                objective obj;
            }
            abstract case cases : Case[0..*] nonunique;
        }",
    );
    write(
        systems,
        "UseCases.sysml",
        "standard library package UseCases {
            abstract use case def UseCase :> Cases::Case;
            abstract use case useCases : UseCase[0..*] nonunique;
        }",
    );
    write(
        systems,
        "SysML.sysml",
        "standard library package SysML {
            public import Systems::*;
            package Systems {
                public import KerML::*;
                metadata def UseCaseDefinition;
                metadata def PartUsage;
            }
        }",
    );
    write(
        systems,
        "Kit.sysml",
        "standard library package Kit {
            package Tables {
                rendering kitColumns :> Views::asElementTable {
                    view Subject ordered :> columnView { expose Cases::Case::subj; }
                }
            }
        }",
    );
    write(
        "Kernel_Semantic_Library-1.0.0",
        "KerML.kerml",
        "standard library package KerML { public import Root::*; package Root { metaclass Element { feature documentation[0..*]; } } }",
    );
}

struct Table {
    session: TestSession,
    uri: String,
    text: String,
    version: i32,
    _stdlib: tempfile::TempDir,
    _root: tempfile::TempDir,
}

/// A chosen column: its title, and either the place of a declared one or the `id` of an option.
enum Pick<'a> {
    Declared(&'a str, usize),
    New(&'a str, &'a str),
}

impl Table {
    fn open(text: &str) -> Self {
        Self::open_with(text, |_| {})
    }

    /// Like [`Self::open`], with what `more` writes in the library.
    fn open_with(text: &str, more: impl FnOnce(&Path)) -> Self {
        let stdlib = tempfile::tempdir().expect("standard-library fixture");
        library(stdlib.path());
        more(stdlib.path());
        let root = tempfile::tempdir().expect("model workspace");
        let path = root.path().join("Shop.sysml");
        std::fs::write(&path, text).expect("model source");
        let uri = url::Url::from_file_path(&path).unwrap().to_string();
        let root_uri = url::Url::from_directory_path(root.path()).unwrap();
        let mut session = TestSession::new_with_env(&[("SYSMVP_LSP_TEST_STDLIB", stdlib.path())]);
        session.request("initialize", json!({
            "processId": null, "rootUri": root_uri,
            "capabilities": { "workspace": { "applyEdit": true, "workspaceEdit": { "documentChanges": true } } }
        }));
        session.notify("initialized", json!({}));
        session.did_open(&uri, text, 1);
        session.wait_for_publications(&[&uri]);
        Self {
            session,
            uri,
            text: text.to_owned(),
            version: 1,
            _stdlib: stdlib,
            _root: root,
        }
    }

    /// The address of the view called `name`, as a request about it takes it.
    fn address(&mut self, name: &str) -> Value {
        let catalog = self
            .session
            .request("sysmvp/diagramViews", json!({ "modelUri": self.uri }));
        let view = catalog["result"]["views"]
            .as_array()
            .unwrap_or_else(|| panic!("views: {catalog}"))
            .iter()
            .find(|view| view["name"] == name)
            .unwrap_or_else(|| panic!("{name} in {catalog}"));
        json!({
            "projectUri": self.uri,
            "modelDigest": catalog["result"]["modelDigest"],
            "viewHandle": view["handle"],
        })
    }

    fn columns(&mut self, view: &str) -> Value {
        let address = self.address(view);
        let answer = self.session.request("sysmvp/tableColumns", address);
        assert_eq!(answer["result"]["state"], "ready", "{answer}");
        answer["result"]["columns"].clone()
    }

    fn edit_request(&mut self, view: &str, scope: &str, picks: &[Pick], apply: bool) -> Value {
        let mut request = self.address(view);
        request["scope"] = json!(scope);
        request["apply"] = json!(apply);
        request["columns"] = picks
            .iter()
            .map(|pick| match pick {
                Pick::Declared(title, index) => {
                    json!({ "title": title, "source": { "from": "declared", "index": index } })
                }
                Pick::New(title, id) => {
                    json!({ "title": title, "source": { "from": "option", "id": id } })
                }
            })
            .collect();
        request
    }

    fn preview(&mut self, view: &str, scope: &str, picks: &[Pick]) -> Value {
        let request = self.edit_request(view, scope, picks, false);
        let answer = self.session.request("sysmvp/tableColumnsEdit", request);
        assert!(answer["error"].is_null(), "{answer}");
        answer["result"].clone()
    }

    /// The declaration that changes, as it would be written.
    fn after(&mut self, view: &str, scope: &str, picks: &[Pick]) -> String {
        let answer = self.preview(view, scope, picks);
        let text = &answer["edit"]["text"];
        // Every column is on the line the answer says.
        let lines = text["after"]
            .as_str()
            .unwrap_or_else(|| panic!("{answer}"))
            .lines()
            .collect::<Vec<_>>();
        for (pick, line) in picks.iter().zip(text["columnLines"].as_array().unwrap()) {
            let (Pick::Declared(title, _) | Pick::New(title, _)) = pick;
            let line = lines[line.as_u64().unwrap() as usize];
            let title = title.replace('\'', "\\'");
            assert!(
                line.contains("view ") && line.contains(&title),
                "{title} in {line}"
            );
        }
        lines.join("\n")
    }

    fn problems(&mut self, view: &str, picks: &[Pick]) -> Vec<String> {
        let answer = self.preview(view, "rendering", picks);
        answer["edit"]["problems"]
            .as_array()
            .unwrap_or_else(|| panic!("{answer}"))
            .iter()
            .map(|problem| problem["message"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Write the columns: the number of text edits it took, all in one workspace edit.
    fn apply(&mut self, view: &str, scope: &str, picks: &[Pick]) -> usize {
        let request = self.edit_request(view, scope, picks, true);
        let (answer, edit) = self
            .session
            .request_with_workspace_edit("sysmvp/tableColumnsEdit", request);
        assert_eq!(answer["result"]["edit"]["state"], "applied", "{answer}");
        let edit = edit.expect("one workspace edit");
        let mut edits = edit["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .clone();
        let count = edits.len();
        let offset = |text: &str, position: &Value| {
            text.split_inclusive('\n')
                .take(position["line"].as_u64().unwrap() as usize)
                .map(str::len)
                .sum::<usize>()
                + position["character"].as_u64().unwrap() as usize
        };
        edits.sort_by_key(|edit| offset(&self.text, &edit["range"]["start"]));
        for edit in edits.iter().rev() {
            let start = offset(&self.text, &edit["range"]["start"]);
            let end = offset(&self.text, &edit["range"]["end"]);
            self.text
                .replace_range(start..end, edit["newText"].as_str().unwrap());
        }
        self.change(&self.text.clone());
        count
    }

    fn change(&mut self, text: &str) {
        self.text = text.to_owned();
        self.version += 1;
        self.session
            .did_change_full(&self.uri, &self.text, self.version);
        self.session.wait_for_publications(&[&self.uri]);
    }

    fn titles(&mut self, view: &str) -> Vec<String> {
        self.columns(view)["declared"]
            .as_array()
            .unwrap()
            .iter()
            .map(|column| column["title"].as_str().unwrap().to_owned())
            .collect()
    }
}

/// `views` in a shop with two use cases, one of them with a `doc` of its own.
fn shop(views: &str) -> String {
    format!(
        "package Shop {{
    part def Till {{ attribute mass; }}
    use case def Buy {{
        doc /* Buying. */
        subject till : Till;
        actor buyer;
        actor clerk;
        objective {{ doc /* The buyer has the goods. */ }}
    }}
    use case def Refund {{
        subject till : Till;
        actor buyer;
        objective {{ doc /* The buyer has the money. */ }}
    }}
    part till1 : Till {{ attribute :>> mass = 3; }}
{views}
}}
"
    )
}

const SHARED: &str = "    rendering columns :> Views::asElementTable {
        // Agreed with the team.
        view 'subject' ordered :> columnView { expose Cases::Case::subj; }
        view actors ordered :> columnView { filter @SysML::PartUsage; }
        view lost ordered :> columnView {
            expose Till::weight; // gone
        }
        // Ask first.
    }
    view cases : StandardViewDefinitions::GridView {
        expose Shop::*;
        filter @SysML::UseCaseDefinition;
        render columns;
    }";

const OBJECTIVE: &str = "Cases::Case::obj";

#[test]
fn the_window_lists_the_columns_a_table_has_and_could_have() {
    let mut table = Table::open(&shop(SHARED));
    let columns = table.columns("cases");
    assert_eq!(columns["home"]["rendering"], "columns");
    assert_eq!(columns["home"]["scopes"], json!(["rendering"]));
    let declared = columns["declared"].as_array().unwrap();
    // A column a person wrote with a filter is the Actors of the list; one that exposes what the
    // model does not have is kept, and says so.
    assert_eq!(declared[0]["option"], "Cases::Case::subj");
    assert_eq!(declared[1]["option"], "Cases::Case::actors");
    assert_eq!(declared[2]["option"], Value::Null);
    assert_eq!(declared[2]["notFound"], json!(["Till::weight"]));
    let cells = |id: &str| {
        columns["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|option| option["id"] == id)
            .unwrap_or_else(|| panic!("{id} in {columns}"))["cells"]
            .clone()
    };
    assert_eq!(cells("Cases::Case::subj"), json!(["till", "till"]));
    assert_eq!(
        cells("Cases::Case::actors"),
        json!(["buyer, clerk", "buyer"])
    );
    assert_eq!(
        cells(OBJECTIVE),
        json!(["The buyer has the goods.", "The buyer has the money."])
    );
    // The table shows the `doc` of its elements without being asked.
    let options = columns["options"].as_array().unwrap();
    assert!(options
        .iter()
        .all(|option| option["id"] != "KerML::Root::Element::documentation"));
}

#[test]
fn the_attributes_of_the_elements_are_offered_once_for_all_of_them() {
    let mut table = Table::open(&shop(
        "    part till2 : Till { attribute :>> mass = 4; }
    view tills : StandardViewDefinitions::GridView {
        expose till1;
        expose till2;
        render Views::asElementTable;
    }",
    ));
    let columns = table.columns("tills");
    assert_eq!(columns["home"]["rendering"], Value::Null);
    assert_eq!(columns["home"]["scopes"], json!(["view"]));
    let attributes = columns["options"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|option| option["kind"] == "attribute")
        .collect::<Vec<_>>();
    assert_eq!(attributes.len(), 1, "{attributes:?}");
    assert_eq!(attributes[0]["id"], "Shop::Till::mass");
    assert_eq!(attributes[0]["of"], "Till");
    assert_eq!(attributes[0]["cells"], json!(["3", "4"]));
}

#[test]
fn a_change_keeps_the_text_of_the_columns_that_stay() {
    let mut table = Table::open(&shop(SHARED));
    // Moved, renamed and added at once: comments go with their column, and the rest stays.
    let after = table.after(
        "cases",
        "rendering",
        &[
            Pick::Declared("lost", 2),
            Pick::Declared("Who's there?", 1),
            Pick::Declared("subject", 0),
            Pick::New("Objective", OBJECTIVE),
        ],
    );
    assert_eq!(
        after,
        "    rendering columns :> Views::asElementTable {
        view lost ordered :> columnView {
            expose Till::weight; // gone
        }
        view 'Who\\'s there?' ordered :> columnView { filter @SysML::PartUsage; }
        // Agreed with the team.
        view 'subject' ordered :> columnView { expose Cases::Case::subj; }
        view Objective ordered :> columnView { expose Cases::Case::obj; }
        // Ask first.
    }"
    );
    // A quoted name takes the new one in quotes only where it needs them.
    let after = table.after("cases", "rendering", &[Pick::Declared("About", 0)]);
    assert!(after.contains("view About ordered"), "{after}");
}

#[test]
fn a_syntax_error_of_a_library_does_not_stop_an_edit() {
    let write = |root: &Path, name: &str, text: &str| {
        std::fs::write(root.join("SysML_Systems_Library-2.0.0").join(name), text)
            .expect("library file");
    };
    let mut table = Table::open_with(&shop(SHARED).replace("Till", "Counter"), |root| {
        write(
            root,
            "Stock.sysml",
            "package Counter { part def part def; }",
        );
    });
    assert_eq!(table.titles("cases"), ["subject", "actors", "lost"]);
    table.apply("cases", "rendering", &[Pick::Declared("subject", 0)]);
    assert_eq!(table.titles("cases"), ["subject"]);
    // The one to fix is the project's, wherever the library is.
    let broken = format!("{}part def part def;\n", table.text);
    table.change(&broken);
    let address = table.address("cases");
    let answer = table.session.request("sysmvp/tableColumns", address);
    assert_eq!(answer["result"]["state"], "syntax-error", "{answer}");
    assert_eq!(answer["result"]["at"]["uri"], table.uri, "{answer}");
}

#[test]
fn a_rendering_can_lose_every_column_and_be_filled_again() {
    let mut table = Table::open(&shop(&SHARED.replace("        // Ask first.\n", "")));
    assert_eq!(
        table.after("cases", "rendering", &[]),
        "    rendering columns :> Views::asElementTable;"
    );
    assert_eq!(table.apply("cases", "rendering", &[]), 1);
    assert!(table.titles("cases").is_empty());
    let columns = table.columns("cases");
    assert_eq!(columns["home"]["rendering"], "columns");
    table.apply("cases", "rendering", &[Pick::New("Objective", OBJECTIVE)]);
    assert!(table.text.contains(
        "    rendering columns :> Views::asElementTable {
        view Objective ordered :> columnView { expose Cases::Case::obj; }
    }
    view cases"
    ));
    assert_eq!(table.titles("cases"), ["Objective"]);
}

#[test]
fn a_new_table_declares_its_columns_in_its_own_render() {
    let mut table = Table::open(&shop(
        &SHARED.replace("render columns;", "render Views::asElementTable;"),
    ));
    let picks = [
        Pick::New("Actors", "Cases::Case::actors"),
        Pick::New("Objective", OBJECTIVE),
    ];
    table.apply("cases", "view", &picks);
    assert!(
        table.text.contains(
            "        render Views::asElementTable {
            view Actors ordered :> columnView { expose Cases::Case::actors; }
            view Objective ordered :> columnView { expose Cases::Case::obj; }
        }
    }"
        ),
        "{}",
        table.text
    );
    assert_eq!(table.titles("cases"), ["Actors", "Objective"]);
    // And back to none.
    table.apply("cases", "view", &[]);
    assert!(table
        .text
        .contains("        render Views::asElementTable;\n"));
}

#[test]
fn a_rendering_that_other_views_use_changes_for_one_view_or_for_all() {
    let text = shop(&format!(
        "{SHARED}
    view review : StandardViewDefinitions::GridView {{
        expose Shop::*;
        render columns;
    }}"
    ));
    let mut table = Table::open(&text);
    let columns = table.columns("cases");
    assert_eq!(columns["home"]["sharedBy"], json!(["review"]));
    assert_eq!(columns["home"]["scopes"], json!(["view", "rendering"]));
    let picks = [
        Pick::Declared("subject", 0),
        Pick::Declared("lost", 2),
        Pick::New("Objective", OBJECTIVE),
    ];
    // For one view, the columns are copied into it and the shared rendering stays.
    table.apply("cases", "view", &picks);
    assert!(
        table.text.contains(
            "        filter @SysML::UseCaseDefinition;
        render Views::asElementTable {
            // Agreed with the team.
            view 'subject' ordered :> columnView { expose Cases::Case::subj; }
            view lost ordered :> columnView {
                expose Till::weight; // gone
            }
            view Objective ordered :> columnView { expose Cases::Case::obj; }
        }
    }"
        ),
        "{}",
        table.text
    );
    assert_eq!(table.titles("cases"), ["subject", "lost", "Objective"]);
    assert_eq!(table.titles("review"), ["subject", "actors", "lost"]);

    let mut table = Table::open(&text);
    table.apply("cases", "rendering", &picks);
    assert_eq!(table.titles("cases"), ["subject", "lost", "Objective"]);
    assert_eq!(table.titles("review"), ["subject", "lost", "Objective"]);
}

#[test]
fn a_title_that_cannot_be_written_is_refused_with_its_reason() {
    let mut table = Table::open(&shop(SHARED));
    let titles = |first, second| [Pick::Declared(first, 0), Pick::Declared(second, 1)];
    assert_eq!(
        table.problems("cases", &titles("actors", "actors")),
        [
            "Two columns cannot be called “actors”.",
            "Two columns cannot be called “actors”."
        ]
    );
    assert_eq!(
        table.problems("cases", &titles("subject", "start")),
        ["“start” is a name every rendering already has. Choose another."]
    );
    assert_eq!(
        table.problems("cases", &titles("name", "Doc")),
        [
            "The table already has a name column.",
            "The table already has a Doc column."
        ]
    );
}

#[test]
fn the_doc_column_shows_what_the_columns_of_the_person_do_not() {
    const BY_HAND: &str = "    view cases : StandardViewDefinitions::GridView {
        expose Shop::*;
        filter @SysML::UseCaseDefinition;
        render Views::asElementTable {
            view Description ordered :> columnView { expose SysML::Element::documentation; }
        }
    }";
    let mut table = Table::open(&shop(BY_HAND));
    let columns = table.columns("cases");
    assert_eq!(columns["declared"][0]["option"], Value::Null);
    assert_eq!(columns["declared"][0]["notFound"], json!([]));
    let mut cells = |picks: &[Pick]| table.preview("cases", "view", picks)["docCells"].clone();
    let description = || Pick::Declared("Description", 0);
    let objective = || Pick::New("Objective", OBJECTIVE);
    assert_eq!(cells(&[]), json!(["Buying.", "The buyer has the money."]));
    assert_eq!(cells(&[objective()]), json!(["Buying.", null]));
    // The doc of an element says nothing of its objective, so that one stays.
    assert_eq!(
        cells(&[description()]),
        json!([null, "The buyer has the money."])
    );
    assert_eq!(cells(&[description(), objective()]), Value::Null);

    let mut table = Table::open(&shop(BY_HAND).replace("        doc /* Buying. */\n", ""));
    let preview = table.preview("cases", "view", &[description()]);
    assert_eq!(
        preview["docCells"],
        json!(["The buyer has the goods.", "The buyer has the money."])
    );
}

#[test]
fn a_file_that_does_not_parse_is_named_instead_of_edited() {
    let mut table = Table::open(&shop(SHARED));
    let broken = table
        .text
        .replace("filter @SysML::PartUsage; }", "filter @SysML::PartUsage }");
    let line = broken
        .lines()
        .position(|line| line.contains("PartUsage }"))
        .unwrap();
    table.change(&broken);
    let address = table.address("cases");
    let answer = table.session.request("sysmvp/tableColumns", address);
    assert_eq!(answer["result"]["state"], "syntax-error", "{answer}");
    assert_eq!(answer["result"]["at"]["uri"], table.uri);
    assert_eq!(answer["result"]["at"]["range"][0], line);
}

#[test]
fn a_rendering_of_a_library_is_copied_into_the_view() {
    let mut table = Table::open(&shop(
        "    view cases : StandardViewDefinitions::GridView {
        expose Shop::*;
        filter @SysML::UseCaseDefinition;
        render Kit::Tables::kitColumns;
    }",
    ));
    let columns = table.columns("cases");
    assert_eq!(columns["home"]["library"], "Kit");
    assert_eq!(columns["home"]["scopes"], json!(["view"]));
    let picks = [
        Pick::Declared("About", 0),
        Pick::New("Actors", "Cases::Case::actors"),
    ];
    table.apply("cases", "view", &picks);
    assert!(
        table.text.contains(
            "        render Views::asElementTable {
            view About ordered :> columnView { expose Cases::Case::subj; }
            view Actors ordered :> columnView { expose Cases::Case::actors; }
        }"
        ),
        "{}",
        table.text
    );
}

#[test]
fn a_column_that_something_refers_to_moves_but_keeps_its_name() {
    let mut table = Table::open(&shop(&format!(
        "{SHARED}
    rendering more :> Views::asElementTable {{ view again ordered :> columns::actors; }}"
    )));
    let columns = table.columns("cases");
    assert_eq!(columns["declared"][0]["referenced"], false);
    assert_eq!(columns["declared"][1]["referenced"], true);
    let after = table.after(
        "cases",
        "rendering",
        &[
            Pick::Declared("actors", 1),
            Pick::Declared("subject", 0),
            Pick::Declared("lost", 2),
        ],
    );
    assert!(after.find("view actors") < after.find("view 'subject'"));
    let renamed = [
        Pick::Declared("subject", 0),
        Pick::Declared("who", 1),
        Pick::Declared("lost", 2),
    ];
    for picks in [&renamed[..], &renamed[..1]] {
        let request = table.edit_request("cases", "rendering", picks, false);
        let answer = table.session.request("sysmvp/tableColumnsEdit", request);
        assert_eq!(answer["error"]["data"]["code"], "referenced", "{answer}");
    }
}

#[test]
fn a_rendering_on_one_line_takes_a_line_for_each_column() {
    let mut table = Table::open(&shop(
        "    rendering columns :> Views::asElementTable { view a ordered :> columnView { expose Cases::Case::subj; } }
    view cases : StandardViewDefinitions::GridView { expose Shop::*; filter @SysML::UseCaseDefinition; render columns; }",
    ));
    let after = table.after(
        "cases",
        "rendering",
        &[
            Pick::New("Actors", "Cases::Case::actors"),
            Pick::Declared("Quem é o 'dono'?", 0),
        ],
    );
    assert_eq!(
        after,
        "    rendering columns :> Views::asElementTable {
        view Actors ordered :> columnView { expose Cases::Case::actors; }
        view 'Quem é o \\'dono\\'?' ordered :> columnView { expose Cases::Case::subj; }
    }"
    );
}
