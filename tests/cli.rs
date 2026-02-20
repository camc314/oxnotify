use assert_cmd::Command;
use predicates::prelude::*;

fn bin() -> Command {
    Command::new(assert_cmd::cargo::cargo_bin!("oxnotify"))
}

#[test]
fn info_json_reports_expected_shape() {
    let assert = bin().args(["info", "--json"]).assert().success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).expect("valid utf8 output");
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("valid json output");

    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "info");
    assert_eq!(value["platform"], "macos");
    assert_eq!(value["backend"], "notify-rust");
}

#[test]
fn capabilities_human_includes_platform_header() {
    bin()
        .arg("capabilities")
        .assert()
        .success()
        .stdout(predicate::str::contains("Platform: macOS"));
}

#[test]
fn send_rejects_urgency_on_macos() {
    bin()
        .args(["send", "--summary", "Hello", "--urgency", "critical"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "--urgency is not supported on macOS",
        ));
}

#[test]
fn validate_succeeds_with_summary() {
    bin()
        .args(["validate", "--summary", "Hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Validation succeeded."));
}
