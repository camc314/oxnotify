use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("{message}")]
    Validation {
        message: String,
        hint: Option<String>,
    },

    #[error("{message}")]
    Helper {
        message: String,
        hint: Option<String>,
    },

    #[error("dialog cancelled")]
    Cancelled { reason: String },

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

    pub fn helper_with_hint(message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::Helper {
            message: message.into(),
            hint: Some(hint.into()),
        }
    }

    pub fn helper(message: impl Into<String>) -> Self {
        Self::Helper {
            message: message.into(),
            hint: None,
        }
    }

    pub fn cancelled(reason: impl Into<String>) -> Self {
        Self::Cancelled {
            reason: reason.into(),
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Validation { .. } => 2,
            Self::Notify(_) => 3,
            Self::Cancelled { .. } => 4,
            Self::Helper { .. } | Self::Io(_) | Self::Json(_) => 1,
        }
    }

    pub fn hint(&self) -> Option<&str> {
        match self {
            Self::Validation {
                hint: Some(hint), ..
            }
            | Self::Helper {
                hint: Some(hint), ..
            } => Some(hint),
            _ => None,
        }
    }

    pub fn cancel_reason(&self) -> Option<&str> {
        match self {
            Self::Cancelled { reason } => Some(reason),
            _ => None,
        }
    }
}

impl From<notify_rust::error::Error> for CliError {
    fn from(value: notify_rust::error::Error) -> Self {
        Self::Notify(value.to_string())
    }
}
