//! Presentation regressions over the canonical source-to-product corpus.
use diagram_draw::{draw_input_from_payload, render_svg_from_payload};
use serde_json::Value;

fn product(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/snapshots/generation")
        .join(format!("{name}.md"));
    let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let json = text
        .split_once("## diagram.json\n~~~json\n")
        .unwrap()
        .1
        .split_once("\n~~~")
        .unwrap()
        .0;
    serde_json::from_str(json).unwrap()
}

/// The messages drawn, with the contradicted ones.
fn messages(svg: &str) -> usize {
    svg.matches("class=\"sequence-message\"").count()
        + svg
            .matches("class=\"sequence-message contradicted\"")
            .count()
}

#[test]
fn incompatible_products_do_not_fall_through_to_legacy_empty_drawings() {
    for version in [
        serde_json::json!(diagram_product::SCHEMA_VERSION - 1),
        serde_json::json!(diagram_product::SCHEMA_VERSION + 1),
        Value::Null,
    ] {
        let mut payload = product("sequence_shared_part_endpoints");
        payload["schemaVersion"] = version;
        let error = render_svg_from_payload(&payload, 1000.0, 700.0).unwrap_err();
        assert!(
            matches!(error, diagram_draw::pipeline::PipelineError::InvalidPayload(message)
            if message.contains("unsupported diagram product schema version"))
        );
    }
}

#[test]
fn supported_shared_anonymous_reply_and_self_messages_draw() {
    for (name, count) in [
        ("sequence_shared_part_endpoints", 2),
        ("sequence_shared_events_fan_in_out", 4),
        ("sequence_anonymous_messages", 3),
        ("sequence_reply_and_self", 3),
    ] {
        let svg = render_svg_from_payload(&product(name), 1000.0, 700.0).unwrap();
        assert_eq!(messages(&svg), count, "{name}: {svg}");
        assert!(!svg.contains("No part or port"));
    }
}

#[test]
fn anonymous_labels_stay_empty_and_payload_labels_remain_visible() {
    let product = product("sequence_anonymous_messages");
    let input = draw_input_from_payload(&product).unwrap();
    let messages = &input["meta"]["sequenceDiagram"]["messages"];
    assert_eq!(messages[0]["name"], "");
    assert_eq!(messages[1]["name"], "");
    assert_eq!(messages[1]["item"], "Funny");
    assert_eq!(messages[2]["name"], "Named");
    let svg = render_svg_from_payload(&product, 1000.0, 700.0).unwrap();
    assert!(svg.contains(">Named</tspan>"), "{svg}");
    assert_eq!(svg.matches(">of Funny</tspan>").count(), 2, "{svg}");
}

#[test]
fn partial_sequences_preserve_useful_messages_and_show_the_limitation() {
    // A contradiction leaves out no message: the statement that closes the cycle is drawn red.
    for (name, code, count) in [
        ("sequence_event_cycle", "sequence-ordering-cycle", 3),
        ("sequence_receive_event_cycle", "sequence-ordering-cycle", 2),
        (
            "sequence_message_cycle_and_blocked",
            "sequence-ordering-cycle",
            4,
        ),
        ("sequence_omitted_nested", "sequence-content-omitted", 1),
        ("sequence_omitted_structured", "sequence-content-omitted", 1),
        ("sequence_recovery", "parse-recovery", 1),
    ] {
        let svg = render_svg_from_payload(&product(name), 1000.0, 700.0).unwrap();
        assert_eq!(messages(&svg), count, "{name}");
        assert!(svg.contains("Incomplete projection"));
        assert!(svg.contains(code));
        assert!(!svg.contains("No part or port"));
    }
}

/// A lifeline is solid between two neighbours that the model orders, and a line beside it goes round
/// those that are free. `tests/sequence_order.rs` reads what the two say.
#[test]
fn a_lifeline_is_solid_only_where_the_model_sets_the_order() {
    for (name, solid, bypasses) in [
        ("sequence_alarm_call", 2, 0),
        ("sequence_readings_in_any_order", 2, 1),
        ("sequence_crossing_messages", 11, 0),
    ] {
        let svg = render_svg_from_payload(&product(name), 1000.0, 700.0).unwrap();
        let count = |class: &str| svg.matches(&format!("class=\"{class}\"")).count();
        assert_eq!(
            [count("sequence-order-set"), count("sequence-order-bypass")],
            [solid, bypasses],
            "{name}: {svg}"
        );
    }
}

/// `event closingBell;` has no name of its own, so the drawing gives that of what it stands for.
#[test]
fn an_event_that_no_message_reaches_is_drawn_with_a_name() {
    let product = product("sequence_events_without_message");
    let svg = render_svg_from_payload(&product, 1000.0, 700.0).unwrap();
    let names = [
        "openedForTheDay",
        "bookChosen",
        "stampBook",
        "returnPlanned",
        "closingBell",
    ];
    // These five, and the four that a message leaves from or arrives at.
    let events = svg.matches("class=\"sequence-event\"").count();
    assert_eq!(events, names.len() + 4);
    for name in names {
        assert!(svg.contains(&format!(">{name}</tspan>")), "{name}: {svg}");
    }
    assert!(!svg.contains("countVisitors"), "{svg}");
}

#[test]
fn the_heads_name_the_subject_the_actors_and_the_ports() {
    let product = product("sequence_use_case_ports");
    let input = draw_input_from_payload(&product).unwrap();
    let heads = input["meta"]["sequenceDiagram"]["lifelines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|lifeline| {
            (
                lifeline["keyword"].as_str().unwrap(),
                lifeline["name"].as_str().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        heads,
        [
            ("subject", "station"),
            ("port", "plug"),
            ("port", "network"),
            ("actor", "driver"),
            ("actor", "car"),
            ("actor", "operator"),
        ]
    );
}

#[test]
fn only_the_statement_that_closes_a_cycle_is_drawn_as_a_contradiction() {
    let svg = render_svg_from_payload(&product("sequence_contradiction"), 1000.0, 700.0).unwrap();
    assert_eq!(
        svg.matches("class=\"sequence-succession contradicted\"")
            .count(),
        1,
        "{svg}"
    );
    assert_eq!(
        svg.matches("class=\"sequence-event contradicted\"").count(),
        3
    );
    assert_eq!(messages(&svg), 4);
}
