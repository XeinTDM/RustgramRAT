use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub command_name: String,
    pub args: Vec<String>,
    pub raw_args: String,
    pub user_id: u64,
    pub file_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResponse {
    pub success: bool,
    pub message: String,
    pub parse_mode: Option<String>,
}

impl CommandResponse {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            parse_mode: None,
        }
    }

    pub fn success_html(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            parse_mode: Some("Html".to_string()),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            parse_mode: None,
        }
    }
}
