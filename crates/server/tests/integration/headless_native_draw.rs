//! elan8/spec42#176: native headless SVG is prepare + elkrs layout + diagram_draw, with no QuickJS.

use sysmvp::headless_renderer::render_native_svg;

fn schema6_sequence_payload() -> String {
    serde_json::json!({
        "schemaVersion": diagram_product::SCHEMA_VERSION,
        "documents": [{ "uri": "file:///model.sysml" }],
        "sources": [{ "document": 0, "range": [0, 0, 0, 1] }],
        "references": [{ "kind": "qualified-name" }],
        "selectedView": { "reference": 0, "kind": "sequence-view", "name": "Interaction", "source": 0 },
        "completeness": { "status": "complete", "reasons": [] },
        "projection": {
            "kind": "sequence-view",
            "exposedRoots": [0],
            "nodes": [
                {
                    "reference": 0,
                    "metaclass": "OccurrenceDefinition",
                    "notationRole": "usage",
                    "name": "Interaction",
                    "typing": { "status": "absent" },
                    "owner": null,
                    "source": 0,
                    "compartments": []
                },
                {
                    "reference": 0,
                    "metaclass": "PartUsage",
                    "notationRole": "usage",
                    "name": "client",
                    "typing": { "status": "absent" },
                    "owner": 0,
                    "source": 0,
                    "compartments": []
                },
                {
                    "reference": 0,
                    "metaclass": "PartUsage",
                    "notationRole": "usage",
                    "name": "server",
                    "typing": { "status": "absent" },
                    "owner": 0,
                    "source": 0,
                    "compartments": []
                },
                {
                    "reference": 0,
                    "metaclass": "FlowUsage",
                    "notationRole": "usage",
                    "name": "request",
                    "typing": { "status": "absent" },
                    "owner": 0,
                    "source": 0,
                    "compartments": []
                }
            ],
            "relationships": [],
            "edges": [],
            "metadata": { "participants": [1, 2], "messages": [3] },
            "scene": {
                "kind": "sequence",
                "lifelines": [
                    { "node": 1, "head": "part", "owner": null },
                    { "node": 2, "head": "part", "owner": null }
                ],
                "events": [
                    { "node": null, "lifeline": 0, "follows": [] },
                    { "node": null, "lifeline": 1, "follows": [0] }
                ],
                "messages": [{
                    "node": 3,
                    "label": "request",
                    "source": { "status": "resolved", "event": 0 },
                    "target": { "status": "resolved", "event": 1 },
                    "phase": null,
                    "provenance": "authored",
                    "navigation": 0
                }],
                "successions": [],
                "phases": [],
                "rows": [{ "events": [0, 1], "phase": null }],
                "contradictions": []
            }
        }
    })
    .to_string()
}

#[test]
fn native_sequence_svg_has_lifelines_and_the_authored_message() {
    let svg = render_native_svg(&schema6_sequence_payload())
        .unwrap_or_else(|err| panic!("native sequence export failed: {err}"));
    assert!(svg.contains("sequence-lifeline"), "sequence SVG:\n{svg}");
    assert!(svg.contains("client"), "sequence SVG:\n{svg}");
    assert!(svg.contains("server"), "sequence SVG:\n{svg}");
    assert!(svg.contains("request"), "sequence SVG:\n{svg}");
}

#[test]
fn catalog_views_render_without_falling_back_to_quickjs() {
    let svg = render_native_svg(r#"{"view":"browser-view","selectedViewName":"x","generalViewGraph":{"nodes":[{"id":"root","name":"Root","type":"part"}],"edges":[]}}"#)
        .unwrap_or_else(|err| panic!("native browser export failed: {err}"));
    assert!(svg.contains("<svg"), "browser SVG:\n{svg}");
    assert!(svg.contains("Root"), "browser SVG:\n{svg}");
}
