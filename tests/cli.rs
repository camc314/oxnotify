use std::fs;
use std::os::unix::fs::PermissionsExt;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn bin() -> Command {
    Command::new(assert_cmd::cargo::cargo_bin!("oxnotify"))
}

fn mock_helper(script_body: &str) -> (TempDir, String) {
    let temp = tempfile::tempdir().expect("temp dir should create");
    let path = temp.path().join("dialog-helper.sh");

    fs::write(&path, script_body).expect("script should write");
    let mut perms = fs::metadata(&path)
        .expect("metadata should load")
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&path, perms).expect("permissions should apply");

    (temp, path.to_string_lossy().into_owned())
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

#[test]
fn dialog_returns_selected_button() {
    let (temp, helper) =
        mock_helper("#!/bin/sh\necho '{\"status\":\"selected\",\"button\":\"Proceed\"}'\nexit 0\n");

    let _keep = temp;

    bin()
        .env("OXNOTIFY_DIALOG_HELPER", helper)
        .args([
            "dialog",
            "--message",
            "Deploy now?",
            "--primary-button",
            "Proceed",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Dialog result: button=\"Proceed\"",
        ));
}

#[test]
fn dialog_cancelled_returns_code_four_and_json_reason() {
    let (temp, helper) =
        mock_helper("#!/bin/sh\necho '{\"status\":\"cancelled\",\"reason\":\"escape\"}'\nexit 4\n");

    let _keep = temp;

    let assert = bin()
        .env("OXNOTIFY_DIALOG_HELPER", helper)
        .args(["dialog", "--message", "Deploy now?", "--json"])
        .assert()
        .code(4);

    let stderr = String::from_utf8(assert.get_output().stderr.clone()).expect("valid utf8 output");
    let value: serde_json::Value = serde_json::from_str(&stderr).expect("valid json output");

    assert_eq!(value["ok"], false);
    assert_eq!(value["command"], "dialog");
    assert_eq!(value["code"], 4);
    assert_eq!(value["dialog"]["status"], "cancelled");
    assert_eq!(value["dialog"]["reason"], "escape");
}

#[test]
fn dialog_ignores_quiet_flag_for_human_output() {
    let (temp, helper) =
        mock_helper("#!/bin/sh\necho '{\"status\":\"selected\",\"button\":\"OK\"}'\nexit 0\n");

    let _keep = temp;

    bin()
        .env("OXNOTIFY_DIALOG_HELPER", helper)
        .args(["--quiet", "dialog", "--message", "Heads up"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dialog result: button=\"OK\""));
}
