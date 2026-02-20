use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::cli::DialogArgs;
use crate::error::CliError;

#[derive(Debug, Clone, Serialize)]
pub struct DialogResult {
    pub button: String,
}

#[derive(Debug, Clone)]
struct DialogOptions {
    title: String,
    message: String,
    primary_button: String,
    secondary_button: Option<String>,
    icon: Option<String>,
    timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct HelperResponse {
    status: String,
    button: Option<String>,
    reason: Option<String>,
}

pub fn run_dialog(args: &DialogArgs) -> Result<DialogResult, CliError> {
    let options = normalize_dialog_args(args)?;
    let helper_path = helper_binary_path();

    let mut command = Command::new(&helper_path);
    command
        .arg("--title")
        .arg(&options.title)
        .arg("--message")
        .arg(&options.message)
        .arg("--primary")
        .arg(&options.primary_button);

    if let Some(secondary) = &options.secondary_button {
        command.arg("--secondary").arg(secondary);
    }

    if let Some(icon) = &options.icon {
        command.arg("--icon").arg(icon);
    }

    if let Some(timeout) = options.timeout {
        command.arg("--timeout").arg(timeout.to_string());
    }

    let output = command.output().map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            return CliError::helper_with_hint(
                format!("dialog helper not found at {}", helper_path.display()),
                "build helper with `swiftc helper/dialog-helper.swift -o helper/dialog-helper` or set OXNOTIFY_DIALOG_HELPER",
            );
        }

        CliError::Io(err)
    })?;

    let response = parse_helper_response(&output.stdout, &output.stderr)?;

    match response.status.as_str() {
        "selected" => {
            let button = response.button.ok_or_else(|| {
                CliError::helper("dialog helper returned selected status without a button")
            })?;
            Ok(DialogResult { button })
        }
        "cancelled" => {
            let reason = response.reason.unwrap_or_else(|| "unknown".to_owned());
            Err(CliError::cancelled(reason))
        }
        other => Err(CliError::helper(format!(
            "dialog helper returned unknown status: {other}"
        ))),
    }
}

fn parse_helper_response(stdout: &[u8], stderr: &[u8]) -> Result<HelperResponse, CliError> {
    serde_json::from_slice(stdout).map_err(|_| {
        let stderr_text = String::from_utf8_lossy(stderr).trim().to_owned();
        let stdout_text = String::from_utf8_lossy(stdout).trim().to_owned();

        let message = if !stderr_text.is_empty() {
            format!("dialog helper produced invalid JSON: {stderr_text}")
        } else if !stdout_text.is_empty() {
            format!("dialog helper produced invalid JSON: {stdout_text}")
        } else {
            "dialog helper produced no output".to_owned()
        };

        CliError::helper_with_hint(
            message,
            "ensure the helper prints one JSON object to stdout",
        )
    })
}

fn helper_binary_path() -> PathBuf {
    if let Ok(path) = std::env::var("OXNOTIFY_DIALOG_HELPER") {
        return PathBuf::from(path);
    }

    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("helper")
        .join("dialog-helper")
}

fn normalize_dialog_args(args: &DialogArgs) -> Result<DialogOptions, CliError> {
    if args.message.trim().is_empty() {
        return Err(CliError::validation_with_hint(
            "dialog message is required",
            "use --message <TEXT>",
        ));
    }

    if args.title.trim().is_empty() {
        return Err(CliError::validation_with_hint(
            "dialog title cannot be empty",
            "pass a non-empty --title",
        ));
    }

    if args.primary_button.trim().is_empty() {
        return Err(CliError::validation_with_hint(
            "primary button label cannot be empty",
            "pass a non-empty --primary-button",
        ));
    }

    if let Some(timeout) = args.timeout {
        if timeout == 0 {
            return Err(CliError::validation_with_hint(
                "--timeout must be greater than zero",
                "use --timeout <SECONDS> with a positive value",
            ));
        }
    }

    if let Some(secondary) = &args.secondary_button {
        if secondary.trim().is_empty() {
            return Err(CliError::validation_with_hint(
                "secondary button label cannot be empty",
                "remove --secondary-button or pass a non-empty label",
            ));
        }

        if secondary == &args.primary_button {
            return Err(CliError::validation_with_hint(
                "secondary button must differ from primary button",
                "use distinct labels for --primary-button and --secondary-button",
            ));
        }
    }

    Ok(DialogOptions {
        title: args.title.clone(),
        message: args.message.clone(),
        primary_button: args.primary_button.clone(),
        secondary_button: args.secondary_button.clone(),
        icon: args.icon.clone(),
        timeout: args.timeout,
    })
}

#[cfg(test)]
mod tests {
    use super::{normalize_dialog_args, parse_helper_response};
    use crate::cli::DialogArgs;

    fn base_args() -> DialogArgs {
        DialogArgs {
            title: "oxnotify".to_owned(),
            message: "Hello".to_owned(),
            primary_button: "OK".to_owned(),
            secondary_button: None,
            icon: None,
            timeout: None,
        }
    }

    #[test]
    fn rejects_empty_message() {
        let mut args = base_args();
        args.message = "   ".to_owned();

        let err = normalize_dialog_args(&args).expect_err("expected validation error");
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn rejects_duplicate_button_labels() {
        let mut args = base_args();
        args.secondary_button = Some("OK".to_owned());

        let err = normalize_dialog_args(&args).expect_err("expected validation error");
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn rejects_invalid_timeout() {
        let mut args = base_args();
        args.timeout = Some(0);

        let err = normalize_dialog_args(&args).expect_err("expected validation error");
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn parses_selected_response() {
        let output = br#"{"status":"selected","button":"Proceed"}"#;
        let response = parse_helper_response(output, b"").expect("response should parse");

        assert_eq!(response.status, "selected");
        assert_eq!(response.button.as_deref(), Some("Proceed"));
    }

    #[test]
    fn parses_cancelled_response() {
        let output = br#"{"status":"cancelled","reason":"escape"}"#;
        let response = parse_helper_response(output, b"").expect("response should parse");

        assert_eq!(response.status, "cancelled");
        assert_eq!(response.reason.as_deref(), Some("escape"));
    }
}
