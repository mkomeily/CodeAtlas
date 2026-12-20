use std::{path::PathBuf, process::Command};

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/php")
}

#[test]
fn scan_json_contains_expected_symbol() {
    let output = Command::new(env!("CARGO_BIN_EXE_codeatlas"))
        .arg("scan")
        .arg(fixture_dir())
        .arg("--json")
        .output()
        .unwrap();
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["schema_version"], 1);
    let files = json["files"].as_array().unwrap();
    assert_eq!(files.len(), 3);
    assert!(files.iter().all(|file| file["has_syntax_errors"] == false));
    let names: Vec<_> = files
        .iter()
        .flat_map(|f| f["symbols"].as_array().unwrap())
        .map(|s| s["qualified_name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"\\Demo\\Shop\\Cart::total"));
    assert!(names.contains(&"\\legacy_version"));
}

#[test]
fn missing_path_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_codeatlas"))
        .arg("scan")
        .arg(fixture_dir().join("not-found.php"))
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn parse_prints_tree() {
    let output = Command::new(env!("CARGO_BIN_EXE_codeatlas"))
        .arg("parse")
        .arg(fixture_dir().join("Cart.php"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("class_declaration"));
}
