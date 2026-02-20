use std::io::Read;

use notify_rust::Notification;
use serde::Serialize;

use crate::cli::SendArgs;
use crate::error::CliError;

#[derive(Debug, Clone, Serialize)]
pub struct SendResult {
    pub summary: String,
    pub body: Option<String>,
    pub appname: Option<String>,
    pub icon: Option<String>,
    pub subtitle: Option<String>,
    pub sound: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidateResult {
    pub validated: bool,
    pub summary: String,
    pub body: Option<String>,
    pub appname: Option<String>,
    pub icon: Option<String>,
    pub subtitle: Option<String>,
    pub sound: Option<String>,
}

#[derive(Debug, Clone)]
struct SendOptions {
    summary: String,
    body: Option<String>,
    appname: Option<String>,
    icon: Option<String>,
    subtitle: Option<String>,
    sound: Option<String>,
}

pub fn run_send(args: &SendArgs) -> Result<SendResult, CliError> {
    let options = normalize_send_args(args, None)?;

    let mut notification = Notification::new();
    notification.summary(&options.summary);

    if let Some(body) = &options.body {
        notification.body(body);
    }
    if let Some(appname) = &options.appname {
        notification.appname(appname);
    }
    if let Some(icon) = &options.icon {
        notification.icon(icon);
    }
    if let Some(subtitle) = &options.subtitle {
        notification.subtitle(subtitle);
    }
    if let Some(sound) = &options.sound {
        notification.sound_name(sound);
    }

    notification.show()?;

    Ok(SendResult {
        summary: options.summary,
        body: options.body,
        appname: options.appname,
        icon: options.icon,
        subtitle: options.subtitle,
        sound: options.sound,
    })
}

pub fn run_validate(args: &SendArgs) -> Result<ValidateResult, CliError> {
    let options = normalize_send_args(args, None)?;

    Ok(ValidateResult {
        validated: true,
        summary: options.summary,
        body: options.body,
        appname: options.appname,
        icon: options.icon,
        subtitle: options.subtitle,
        sound: options.sound,
    })
}

fn normalize_send_args(
    args: &SendArgs,
    stdin_override: Option<&str>,
) -> Result<SendOptions, CliError> {
    if args.timeout.is_some() {
        return Err(CliError::validation_with_hint(
            "--timeout is not supported on macOS",
            "remove --timeout for macOS notifications",
        ));
    }

    if args.urgency.is_some() {
        return Err(CliError::validation_with_hint(
            "--urgency is not supported on macOS",
            "remove --urgency for macOS notifications",
        ));
    }

    let stdin_text = if args.stdin_summary || args.stdin_body {
        Some(match stdin_override {
            Some(value) => value.to_owned(),
            None => read_stdin()?,
        })
    } else {
        None
    };

    let summary = if args.stdin_summary {
        stdin_text.as_deref().unwrap_or_default().to_owned()
    } else {
        args.summary.clone().unwrap_or_default()
    };

    if summary.trim().is_empty() {
        return Err(CliError::validation_with_hint(
            "notification summary is required",
            "use --summary <TEXT> or --stdin-summary",
        ));
    }

    let body = if args.stdin_body {
        Some(stdin_text.unwrap_or_default())
    } else {
        args.body.clone()
    };

    Ok(SendOptions {
        summary,
        body,
        appname: args.appname.clone(),
        icon: args.icon.clone(),
        subtitle: args.subtitle.clone(),
        sound: args.sound.clone(),
    })
}

fn read_stdin() -> Result<String, CliError> {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::normalize_send_args;
    use crate::cli::SendArgs;

    fn base_args() -> SendArgs {
        SendArgs {
            summary: Some("Title".to_owned()),
            body: None,
            appname: None,
            icon: None,
            subtitle: None,
            sound: None,
            stdin_summary: false,
            stdin_body: false,
            timeout: None,
            urgency: None,
        }
    }

    #[test]
    fn rejects_missing_summary() {
        let mut args = base_args();
        args.summary = None;

        let err = normalize_send_args(&args, None).expect_err("expected validation error");
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn stdin_summary_overrides_arg_summary() {
        let mut args = base_args();
        args.stdin_summary = true;

        let options =
            normalize_send_args(&args, Some("FromStdin")).expect("expected valid options");
        assert_eq!(options.summary, "FromStdin");
    }

    #[test]
    fn rejects_timeout_on_macos() {
        let mut args = base_args();
        args.timeout = Some(1000);

        let err = normalize_send_args(&args, None).expect_err("expected validation error");
        assert_eq!(err.exit_code(), 2);
    }
}
