use serde_json::{json, Value};

use super::harness::TestSession;

const URI: &str = "file:///c:/spec42-lsp-tests/traceability-map.sysml";
const MODEL: &str = "package Brakes {
    requirement <'N-1'> need { doc /* The driver
        steers while braking. */ }
    requirement slip { requirement measured; }
    action modulate;
    part def Controller { perform modulate; }
    part controller : Controller;
    satisfy need by modulate;
}";

fn result(response: Value) -> Value {
    assert!(response.get("error").is_none(), "{response}");
    response["result"].clone()
}

fn at(session: &mut TestSession, line: u32, character: u32) -> Value {
    result(session.request(
        "spec42/traceFocus",
        json!({ "modelUri": URI, "at": { "by": "position", "line": line, "character": character } }),
    ))
}

fn levels(session: &mut TestSession, side: &str, elements: &[Value]) -> Value {
    result(session.request(
        "spec42/traceLevels",
        json!({ "modelUri": URI, "side": side, "elements": elements }),
    ))
}

#[test]
fn a_trace_is_read_one_level_at_a_time() {
    let mut session =
        TestSession::new_with_env(&[("SPEC42_LSP_TEST_NO_STDLIB", std::path::Path::new("1"))]);
    session.initialize_default("traceability_map");
    session.did_open(URI, MODEL, 1);
    session.wait_for_diagnostics_version(URI, 1);

    let answer = at(&mut session, 6, 12);
    let focus = &answer["focus"];
    assert_eq!(
        focus["element"],
        json!({
            "token": focus["element"]["token"],
            "kind": "part", "name": "controller", "shortName": null,
            "types": [{ "name": "Controller", "source": { "uri": URI, "range": [5, 13, 5, 23] } }],
            "doc": null, "owners": ["Brakes"], "isPackage": false, "isOrigin": false,
            "source": { "uri": URI, "range": [6, 9, 6, 19] }
        })
    );
    assert_eq!(focus["relation"], json!(null));
    assert_eq!(
        focus["how"],
        json!({ "rows": [], "omitted": 0, "gaps": [] })
    );
    let rows = focus["why"]["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1);
    let performed = &rows[0];
    assert_eq!(performed["relation"]["kind"], "perform");
    assert_eq!(performed["via"], "Controller");
    assert_eq!(performed["continues"], true);

    // The next level is asked for by what the row gives of its element.
    let modulate = &performed["target"]["element"]["token"];
    let next = levels(
        &mut session,
        "why",
        &[
            json!({ "token": modulate, "within": performed["within"] }),
            json!({ "token": "gone", "within": [] }),
        ],
    );
    assert_eq!(next["modelDigest"], answer["modelDigest"]);
    let satisfied = &next["levels"][0]["rows"][0];
    assert_eq!(satisfied["relation"]["kind"], "satisfy");
    assert_eq!(satisfied["target"]["element"]["shortName"], "N-1");
    assert_eq!(
        satisfied["target"]["element"]["doc"],
        "The driver steers while braking."
    );
    assert_eq!(satisfied["continues"], false);
    assert_eq!(satisfied["gaps"], json!(["chain-stops"]));
    assert_eq!(
        next["levels"][1],
        json!({ "rows": [], "omitted": 0, "gaps": [] })
    );

    // The keyword of a statement means the statement, and blank space means nothing.
    let relation = &at(&mut session, 7, 6)["focus"];
    assert_eq!(relation["relation"]["kind"], "satisfy");
    assert_eq!(
        relation["how"]["rows"][0]["target"]["element"]["token"],
        *modulate
    );
    assert_eq!(at(&mut session, 8, 0)["focus"], json!(null));

    // A token means the same element in a later model.
    session.did_change_full(URI, &MODEL.replace("package", "\npackage"), 2);
    session.wait_for_diagnostics_version(URI, 2);
    let moved = result(session.request(
        "spec42/traceFocus",
        json!({ "modelUri": URI, "at": { "by": "element", "token": modulate } }),
    ));
    assert_eq!(moved["focus"]["element"]["source"]["range"][0], 5);
}
