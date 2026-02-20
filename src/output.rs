use serde_json::json;

use crate::commands::capabilities::Capabilities;
use crate::commands::dialog::DialogResult;
use crate::commands::info::Info;
use crate::commands::send::{SendResult, ValidateResult};
use crate::error::CliError;

#[derive(Debug, Clone, Copy)]
pub struct OutputConfig {
    pub json: bool,
    pub quiet: bool,
}

#[derive(Debug, Clone)]
pub enum CommandOutput {
    Send(SendResult),
    Dialog(DialogResult),
    Capabilities(Capabilities),
    Info(Info),
    Validate(ValidateResult),
}

pub fn print_success(output: &CommandOutput, config: &OutputConfig) -> Result<(), CliError> {
    if config.json {
        let payload = match output {
            CommandOutput::Send(send) => json!({
                "ok": true,
                "command": "send",
                "platform": "macos",
                "notification": {
                    "summary": send.summary,
                    "body": send.body,
                    "appname": send.appname,
                    "icon": send.icon,
                    "subtitle": send.subtitle,
                    "sound": send.sound,
                }
            }),
            CommandOutput::Dialog(dialog) => json!({
                "ok": true,
                "command": "dialog",
                "platform": "macos",
                "dialog": {
                    "status": "selected",
                    "button": dialog.button,
                }
            }),
            CommandOutput::Capabilities(capabilities) => json!({
                "ok": true,
                "command": "capabilities",
                "platform": "macos",
                "features": capabilities,
            }),
            CommandOutput::Info(info) => json!({
                "ok": true,
                "command": "info",
                "version": info.version,
                "platform": info.platform,
                "backend": info.backend,
            }),
            CommandOutput::Validate(result) => json!({
                "ok": true,
                "command": "validate",
                "platform": "macos",
                "validated": result.validated,
                "notification": {
                    "summary": result.summary,
                    "body": result.body,
                    "appname": result.appname,
                    "icon": result.icon,
                    "subtitle": result.subtitle,
                    "sound": result.sound,
                }
            }),
        };

        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(());
    }

    if config.quiet && !matches!(output, CommandOutput::Dialog(_)) {
        return Ok(());
    }

    match output {
        CommandOutput::Send(send) => {
            println!(
                "Sent notification on macOS: summary=\"{}\"{}{}",
                send.summary,
                send.subtitle
                    .as_ref()
                    .map(|value| format!(", subtitle=\"{value}\""))
                    .unwrap_or_default(),
                send.sound
                    .as_ref()
                    .map(|value| format!(", sound=\"{value}\""))
                    .unwrap_or_default()
            );
        }
        CommandOutput::Dialog(dialog) => {
            println!("Dialog result: button=\"{}\"", dialog.button);
        }
        CommandOutput::Capabilities(capabilities) => {
            println!("Platform: macOS");
            println!(
                "Supported: {}",
                capabilities.supported_features().join(", ")
            );
            println!(
                "Unsupported: {}",
                capabilities.unsupported_features().join(", ")
            );
        }
        CommandOutput::Info(info) => {
            println!("Version: {}", info.version);
            println!("Platform: {}", info.platform);
            println!("Backend: {}", info.backend);
        }
        CommandOutput::Validate(_) => {
            println!("Validation succeeded.");
        }
    }

    Ok(())
}

pub fn print_error(command: &str, err: &CliError, config: &OutputConfig) -> Result<(), CliError> {
    if config.json {
        let mut payload = json!({
            "ok": false,
            "command": command,
            "code": err.exit_code(),
            "error": err.to_string(),
            "hint": err.hint(),
        });

        if let Some(reason) = err.cancel_reason() {
            payload["dialog"] = json!({
                "status": "cancelled",
                "reason": reason,
            });
        }

        eprintln!("{}", serde_json::to_string_pretty(&payload)?);
    } else if command == "dialog" {
        if let Some(reason) = err.cancel_reason() {
            eprintln!("Dialog cancelled: reason=\"{reason}\"");
            return Ok(());
        }

        eprintln!("Error: {err}");
        if let Some(hint) = err.hint() {
            eprintln!("Hint: {hint}");
        }
    } else {
        eprintln!("Error: {err}");
        if let Some(hint) = err.hint() {
            eprintln!("Hint: {hint}");
        }
    }

    Ok(())
}
