//! A file moved or removed on disk leaves the model, whatever its editor was doing at the time.

use super::harness::TestSession;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const DEFINITIONS: &str = "package Definitions { part def Mast; }";
const USAGE: &str = "package Usage { private import Definitions::*; part mast : Mast; }";

fn uri(path: &Path) -> String {
    url::Url::from_file_path(path).unwrap().to_string()
}

/// Files that declare the package `Definitions`, by file name, once `expected` is the answer.
fn assert_definition_files(session: &mut TestSession, expected: &[&str]) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let response = session.request("workspace/symbol", json!({"query": "Definitions"}));
        let mut files: Vec<String> = response["result"]
            .as_array()
            .unwrap_or_else(|| panic!("workspace symbols: {response}"))
            .iter()
            .filter(|symbol| symbol["name"] == "Definitions")
            .map(|symbol| {
                let uri = url::Url::parse(symbol["location"]["uri"].as_str().unwrap()).unwrap();
                let path = uri.to_file_path().unwrap();
                let folder = path.parent().unwrap().file_name().unwrap();
                format!(
                    "{}/{}",
                    folder.to_str().unwrap(),
                    path.file_name().unwrap().to_str().unwrap()
                )
            })
            .collect();
        files.sort();
        if files == expected {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "`Definitions` should be declared by {expected:?}, not {files:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn session(root: &Path) -> TestSession {
    fs::create_dir_all(root.join("model")).unwrap();
    fs::write(root.join("model/old.sysml"), DEFINITIONS).unwrap();
    fs::write(root.join("model/usage.sysml"), USAGE).unwrap();
    let mut session = TestSession::new();
    session.initialize_with_root("file-moves", &url::Url::from_directory_path(root).unwrap());
    assert_definition_files(&mut session, &["model/old.sysml"]);
    session
}

fn renamed(old: &Path, new: &Path) -> Value {
    json!({"files": [{"oldUri": uri(old), "newUri": uri(new)}]})
}

fn watched(old: &Path, new: &Path) -> Value {
    json!({"changes": [{"uri": uri(old), "type": 3}, {"uri": uri(new), "type": 1}]})
}

/// The editor closes the old document only after it reports the rename, so the deletion arrives
/// while the server still treats that buffer as authoritative.
#[test]
fn renaming_an_open_file_leaves_one_declaration() {
    for reported_by in [
        "workspace/didRenameFiles",
        "workspace/didChangeWatchedFiles",
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let (old, new) = (root.join("model/old.sysml"), root.join("model/new.sysml"));
        let mut session = session(&root);
        session.did_open(&uri(&old), DEFINITIONS, 1);
        session.barrier();

        fs::rename(&old, &new).unwrap();
        session.notify(
            reported_by,
            if reported_by == "workspace/didRenameFiles" {
                renamed(&old, &new)
            } else {
                watched(&old, &new)
            },
        );
        session.barrier();
        session.did_open(&uri(&new), DEFINITIONS, 1);
        session.did_close(&uri(&old));

        assert_definition_files(&mut session, &["model/new.sysml"]);
    }
}

#[test]
fn deleting_an_open_file_removes_it_when_its_editor_closes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let old = root.join("model/old.sysml");
    let mut session = session(&root);
    session.did_open(&uri(&old), DEFINITIONS, 1);
    session.barrier();

    fs::remove_file(&old).unwrap();
    session.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [{"uri": uri(&old), "type": 3}]}),
    );
    session.barrier();
    // The buffer outlives its file: the editor still shows it.
    assert_definition_files(&mut session, &["model/old.sysml"]);

    session.did_close(&uri(&old));
    assert_definition_files(&mut session, &[]);
}

/// Saving the buffer again brings its file back, so closing the editor keeps the document.
#[test]
fn a_file_saved_again_after_its_deletion_survives_the_close() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let old = root.join("model/old.sysml");
    let mut session = session(&root);
    session.did_open(&uri(&old), DEFINITIONS, 1);
    session.barrier();
    fs::remove_file(&old).unwrap();
    session.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [{"uri": uri(&old), "type": 3}]}),
    );
    session.barrier();
    fs::write(&old, DEFINITIONS).unwrap();
    session.did_close(&uri(&old));
    session.barrier();
    assert_definition_files(&mut session, &["model/old.sysml"]);
}

/// VS Code reports a renamed folder as one pair of folder URIs, without its contents.
#[test]
fn renaming_a_folder_moves_every_file_in_it() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut session = session(&root);
    session.did_open(&uri(&root.join("model/old.sysml")), DEFINITIONS, 1);
    session.barrier();

    fs::rename(root.join("model"), root.join("moved")).unwrap();
    session.notify(
        "workspace/didRenameFiles",
        renamed(&root.join("model"), &root.join("moved")),
    );
    session.barrier();
    session.did_close(&uri(&root.join("model/old.sysml")));

    assert_definition_files(&mut session, &["moved/old.sysml"]);
}

#[test]
fn deleting_a_folder_removes_every_file_in_it() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut session = session(&root);

    fs::remove_dir_all(root.join("model")).unwrap();
    session.notify(
        "workspace/didDeleteFiles",
        json!({"files": [{"uri": uri(&root.join("model"))}]}),
    );

    assert_definition_files(&mut session, &[]);
}

/// The editor names files by the path the folder was opened with. Once a file is gone, only its
/// parent folder still tells that this path and the indexed one are the same place.
#[cfg(unix)]
#[test]
fn renaming_a_file_in_a_linked_folder_leaves_one_declaration() {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().canonicalize().unwrap().join("real");
    let link = real.with_file_name("link");
    fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (old, new) = (link.join("model/old.sysml"), link.join("model/new.sysml"));
    let mut session = session(&link);

    fs::rename(&old, &new).unwrap();
    session.notify("workspace/didChangeWatchedFiles", watched(&old, &new));

    assert_definition_files(&mut session, &["model/new.sysml"]);
}

/// On a case-insensitive filesystem the old name still opens the file after the rename.
#[test]
fn renaming_only_the_letter_case_leaves_one_declaration() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let (old, new) = (root.join("model/old.sysml"), root.join("model/Old.sysml"));
    let mut session = session(&root);

    fs::rename(&old, &new).unwrap();
    session.notify("workspace/didChangeWatchedFiles", watched(&old, &new));

    assert_definition_files(&mut session, &["model/Old.sysml"]);
}

/// The renamed folder is a project of its own, and one of its files is open.
#[test]
fn renaming_a_project_folder_moves_the_project() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("model")).unwrap();
    fs::write(
        root.join("model/.project.json"),
        r#"{"name": "moves", "version": "1.0.0", "usage": []}"#,
    )
    .unwrap();
    let mut session = session(&root);
    session.did_open(&uri(&root.join("model/old.sysml")), DEFINITIONS, 1);
    session.barrier();

    fs::rename(root.join("model"), root.join("moved")).unwrap();
    session.notify(
        "workspace/didRenameFiles",
        renamed(&root.join("model"), &root.join("moved")),
    );
    session.barrier();
    session.did_close(&uri(&root.join("model/old.sysml")));

    assert_definition_files(&mut session, &["moved/old.sysml"]);
}
