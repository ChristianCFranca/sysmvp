//! SysML category tokens: `doc` text, definitions, usages, requirements, metadata,
//! relationships and enumerated values each get their own semantic token type.

use sysml_tokens::{
    legend_token_types, semantic_tokens_for_text, TYPE_COMMENT, TYPE_DEFINITION, TYPE_DOC,
    TYPE_ENUM_VALUE, TYPE_KEYWORD, TYPE_METADATA, TYPE_NAMES, TYPE_OPERATOR, TYPE_RELATIONSHIP,
    TYPE_REQUIREMENT, TYPE_TYPE, TYPE_USAGE,
};

/// `(line, text, type)` for every token of `content`.
fn tokens(content: &str) -> Vec<(u32, String, u32)> {
    let data = semantic_tokens_for_text(content).data;
    let lines: Vec<&str> = content.lines().collect();
    let (mut line, mut column) = (0u32, 0u32);
    data.chunks(5)
        .map(|chunk| {
            line += chunk[0];
            column = if chunk[0] == 0 {
                column + chunk[1]
            } else {
                chunk[1]
            };
            let utf16: Vec<u16> = lines[line as usize].encode_utf16().collect();
            let text =
                String::from_utf16_lossy(&utf16[column as usize..(column + chunk[2]) as usize]);
            (line, text, chunk[3])
        })
        .collect()
}

fn type_of(tokens: &[(u32, String, u32)], line: u32, text: &str) -> Option<u32> {
    tokens
        .iter()
        .find(|(l, t, _)| *l == line && t == text)
        .map(|(_, _, ty)| *ty)
}

#[track_caller]
fn assert_type(tokens: &[(u32, String, u32)], line: u32, text: &str, expected: u32) {
    let actual = type_of(tokens, line, text);
    assert_eq!(
        actual.map(|ty| TYPE_NAMES[ty as usize]),
        Some(TYPE_NAMES[expected as usize]),
        "line {line} `{text}`; all tokens: {tokens:?}"
    );
}

#[test]
fn legend_names_every_type_constant() {
    assert_eq!(legend_token_types().len(), TYPE_NAMES.len());
    assert_eq!(legend_token_types()[TYPE_DOC as usize], "sysmlDoc");
    assert_eq!(
        legend_token_types()[TYPE_ENUM_VALUE as usize],
        "sysmlEnumValue"
    );
}

#[test]
fn doc_text_is_documentation_and_comments_stay_comments() {
    let content = "package P {\n    part def Vehicle {\n        doc /* Vehicle doc é */\n        // a note\n        comment /* a comment */\n        /* bare comment */\n        doc Named\n        /* line one\n           line two */\n    }\n}\n";
    let t = tokens(content);
    assert_type(&t, 2, "doc", TYPE_KEYWORD);
    assert_type(&t, 2, "/* Vehicle doc é */", TYPE_DOC);
    assert_type(&t, 3, "// a note", TYPE_COMMENT);
    assert_type(&t, 4, "/* a comment */", TYPE_COMMENT);
    assert_type(&t, 5, "/* bare comment */", TYPE_COMMENT);
    assert_type(&t, 7, "/* line one", TYPE_DOC);
    assert_type(&t, 8, "           line two */", TYPE_DOC);
}

#[test]
fn definitions_usages_and_typing() {
    let content = "package P {\n    part def Engine;\n    attribute def Speed;\n    part def Vehicle {\n        attribute speed : Speed;\n        part engine : Engine;\n        port fuelIn;\n    }\n    part def Car :> Vehicle;\n    action def Drive { in x : Speed; }\n}\n";
    let t = tokens(content);
    assert_type(&t, 1, "Engine", TYPE_DEFINITION);
    assert_type(&t, 2, "Speed", TYPE_DEFINITION);
    assert_type(&t, 4, "speed", TYPE_USAGE);
    assert_type(&t, 4, ":", TYPE_RELATIONSHIP);
    assert_type(&t, 4, "Speed", TYPE_TYPE);
    assert_type(&t, 5, "engine", TYPE_USAGE);
    assert_type(&t, 6, "fuelIn", TYPE_USAGE);
    assert_type(&t, 8, "Car", TYPE_DEFINITION);
    assert_type(&t, 8, ":>", TYPE_RELATIONSHIP);
    assert_type(&t, 9, "Drive", TYPE_DEFINITION);
    assert_type(&t, 9, "x", TYPE_USAGE);
}

#[test]
fn requirements_and_relationship_keywords() {
    let content = "package P {\n    part def Vehicle;\n    requirement def <'R1'> MassReq;\n    concern def Safety;\n    requirement massReq : MassReq;\n    part v : Vehicle;\n    satisfy massReq by v;\n    part def Car specializes Vehicle;\n}\n";
    let t = tokens(content);
    assert_type(&t, 2, "MassReq", TYPE_REQUIREMENT);
    assert_type(&t, 2, "'R1'", TYPE_REQUIREMENT);
    assert_type(&t, 4, "massReq", TYPE_REQUIREMENT);
    assert_type(&t, 6, "satisfy", TYPE_RELATIONSHIP);
    assert_type(&t, 7, "specializes", TYPE_RELATIONSHIP);
}

#[test]
fn metadata_annotations_prefixes_and_definitions() {
    let content = "package P {\n    metadata def Safety;\n    part def Brake {\n        @Safety;\n        metadata s : Safety;\n    }\n    #Safety part def Airbag;\n}\n";
    let t = tokens(content);
    assert_type(&t, 1, "Safety", TYPE_METADATA);
    assert_type(&t, 3, "@Safety", TYPE_METADATA);
    assert_type(&t, 4, "s", TYPE_METADATA);
    assert_type(&t, 4, "Safety", TYPE_METADATA);
    assert_type(&t, 6, "#Safety", TYPE_METADATA);
    assert_type(&t, 6, "Airbag", TYPE_DEFINITION);
}

#[test]
fn enumerated_values() {
    let content = "package P {\n    enum def Colors {\n        enum red;\n        green;\n    }\n    attribute c : Colors = Colors::red;\n}\n";
    let t = tokens(content);
    assert_type(&t, 1, "Colors", TYPE_DEFINITION);
    assert_type(&t, 2, "red", TYPE_ENUM_VALUE);
    assert_type(&t, 3, "green", TYPE_ENUM_VALUE);
    assert_type(&t, 5, "c", TYPE_USAGE);
}

#[test]
fn assignment_colon_is_not_typing() {
    let content =
        "package P {\n    action def A {\n        attribute x;\n        assign x := 1;\n    }\n}\n";
    let t = tokens(content);
    assert!(
        t.iter()
            .all(|(l, text, ty)| !(*l == 3 && text == ":" && *ty == TYPE_RELATIONSHIP)),
        "{t:?}"
    );
}

/// The VS Code extension mirrors the legend: every SysML category must be declared as a token
/// type, and mapped to fallback scopes for both languages, or themes would not paint it.
#[test]
fn the_extension_declares_every_sysml_token_type() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vscode/package.json");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("vscode/package.json"))
            .expect("package.json is JSON");
    let contributes = &manifest["contributes"];
    let declared: Vec<&str> = contributes["semanticTokenTypes"]
        .as_array()
        .expect("semanticTokenTypes")
        .iter()
        .map(|entry| entry["id"].as_str().expect("id"))
        .collect();
    let sysml_types: Vec<&str> = legend_token_types()
        .iter()
        .copied()
        .filter(|name| name.starts_with("sysml"))
        .collect();
    assert_eq!(
        declared, sysml_types,
        "semanticTokenTypes must match the legend"
    );
    for language in ["sysml", "kerml"] {
        let scopes = contributes["semanticTokenScopes"]
            .as_array()
            .expect("semanticTokenScopes")
            .iter()
            .find(|entry| entry["language"] == language)
            .unwrap_or_else(|| panic!("no semanticTokenScopes for {language}"));
        for name in &sysml_types {
            assert!(
                scopes["scopes"][name]
                    .as_array()
                    .is_some_and(|list| !list.is_empty()),
                "{language} has no fallback scopes for {name}"
            );
        }
    }
}

/// Every token spelled `<` or `>` on `line`, in order.
fn angles_on(tokens: &[(u32, String, u32)], line: u32) -> Vec<(&str, u32)> {
    tokens
        .iter()
        .filter(|(l, text, _)| *l == line && matches!(text.as_str(), "<" | ">"))
        .map(|(_, text, ty)| (text.as_str(), *ty))
        .collect()
}

#[test]
fn both_brackets_of_a_short_name_are_operators() {
    let content = "package P {\n    concern def <'CONC-01'> Weather;\n    part def < V > Vehicle;\n    part <'it\\'s'> car : Vehicle;\n    enum def E {\n        <r> red;\n    }\n    part def <'open\n}\n";
    let t = tokens(content);
    let pair = vec![("<", TYPE_OPERATOR), (">", TYPE_OPERATOR)];
    for line in [1, 2, 3, 5] {
        assert_eq!(angles_on(&t, line), pair, "line {line}; all tokens: {t:?}");
    }
    assert_type(&t, 1, "'CONC-01'", TYPE_REQUIREMENT);
    // An unfinished short name, as while typing, has no pair to match yet.
    assert_eq!(angles_on(&t, 7), vec![]);
}

#[test]
fn comparisons_are_not_read_as_short_names() {
    let content = "package P {\n    attribute a = 1;\n    attribute b = 2;\n    attribute low = a < b;\n    attribute high = a > b;\n    attribute both = a < b and b > a;\n}\n";
    let t = tokens(content);
    assert_eq!(angles_on(&t, 3), vec![]);
    assert_eq!(angles_on(&t, 4), vec![(">", TYPE_OPERATOR)]);
    assert_eq!(angles_on(&t, 5), vec![(">", TYPE_OPERATOR)]);
}
