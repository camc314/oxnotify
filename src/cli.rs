use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "oxnotify")]
#[command(version)]
#[command(about = "A macOS-focused CLI wrapper for notify-rust")]
pub struct Cli {
    /// Emit command results as JSON.
    #[arg(long, global = true)]
    pub json: bool,

    /// Suppress human-mode success output.
    #[arg(long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Send a notification.
    Send(SendArgs),

    /// Show a blocking native macOS dialog.
    Dialog(DialogArgs),

    /// Show platform and feature support matrix.
    Capabilities,

    /// Show runtime metadata about this binary.
    Info,

    /// Validate send arguments without posting a notification.
    Validate(SendArgs),
}

impl Commands {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Send(_) => "send",
            Self::Dialog(_) => "dialog",
            Self::Capabilities => "capabilities",
            Self::Info => "info",
            Self::Validate(_) => "validate",
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct SendArgs {
    /// Notification summary/title.
    #[arg(long)]
    pub summary: Option<String>,

    /// Notification body text.
    #[arg(long)]
    pub body: Option<String>,

    /// Application name.
    #[arg(long)]
    pub appname: Option<String>,

    /// Icon name or path.
    #[arg(long)]
    pub icon: Option<String>,

    /// macOS notification subtitle.
    #[arg(long)]
    pub subtitle: Option<String>,

    /// macOS sound name.
    #[arg(long)]
    pub sound: Option<String>,

    /// Read summary from stdin.
    #[arg(long, conflicts_with = "stdin_body")]
    pub stdin_summary: bool,

    /// Read body from stdin.
    #[arg(long)]
    pub stdin_body: bool,

    /// Notification timeout in milliseconds (unsupported on macOS).
    #[arg(long)]
    pub timeout: Option<u32>,

    /// Notification urgency (unsupported on macOS).
    #[arg(long)]
    pub urgency: Option<UrgencyArg>,
}

#[derive(Debug, Clone, Args)]
pub struct DialogArgs {
    /// Dialog title.
    #[arg(long, default_value = "oxnotify")]
    pub title: String,

    /// Dialog message text.
    #[arg(long)]
    pub message: String,

    /// Primary button label.
    #[arg(long, default_value = "OK")]
    pub primary_button: String,

    /// Secondary button label.
    #[arg(long)]
    pub secondary_button: Option<String>,

    /// Icon file path.
    #[arg(long)]
    pub icon: Option<String>,

    /// Auto-dismiss timeout in seconds.
    #[arg(long)]
    pub timeout: Option<u64>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum UrgencyArg {
    Low,
    Normal,
    Critical,
}
