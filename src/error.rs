use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("{message}")]
    Validation {
        message: String,
        hint: Option<String>,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Notification backend error: {0}")]
    Notify(String),

    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

impl CliError {
    pub fn validation_with_hint(message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            hint: Some(hint.into()),
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Validation { .. } => 2,
            Self::Notify(_) => 3,
            Self::Io(_) | Self::Json(_) => 1,
        }
    }

    pub fn hint(&self) -> Option<&str> {
        match self {
            Self::Validation {
                hint: Some(hint), ..
            } => Some(hint),
            _ => None,
        }
    }
}

impl From<notify_rust::error::Error> for CliError {
    fn from(value: notify_rust::error::Error) -> Self {
        Self::Notify(value.to_string())
    }
}
