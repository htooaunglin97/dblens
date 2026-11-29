use serde::Serialize;
use thiserror::Error;

/// Error categories shared by the HTTP API, IPC, and the UI.
///
/// The PostgreSQL adapter maps SQLSTATE codes into these variants so callers
/// do not have to match on driver-specific strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    AuthFailed,
    DatabaseNotFound,
    ConnectionLost,
    TimedOut,
    Cancelled,
    LockTimeout,
    IdleInTransactionTimeout,
    PermissionDenied,
    UndefinedObject,
    SyntaxError,
    TooManyOpenResults,
    Internal,
}

impl ErrorCode {
    /// HTTP status used by the Axum adapter.
    ///
    /// 499 is non-standard, but it lets the UI distinguish a user cancel from a
    /// statement timeout.
    pub fn http_status(self) -> u16 {
        match self {
            Self::AuthFailed => 401,
            Self::PermissionDenied => 403,
            Self::DatabaseNotFound | Self::UndefinedObject => 404,
            Self::SyntaxError => 400,
            Self::TimedOut => 408,
            Self::LockTimeout | Self::IdleInTransactionTimeout | Self::TooManyOpenResults => 409,
            Self::ConnectionLost => 503,
            Self::Cancelled => 499,
            Self::Internal => 500,
        }
    }
}

/// Wire representation of an application error.
///
/// Optional fields are omitted from JSON when empty. `position` is the byte
/// offset PostgreSQL reports for syntax errors.
#[derive(Debug, Clone, Error, Serialize)]
#[error("{message}")]
pub struct DomainError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sqlstate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
}

impl DomainError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            sqlstate: None,
            detail: None,
            hint: None,
            position: None,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Internal, message)
    }

    pub fn with_sqlstate(mut self, sqlstate: impl Into<String>) -> Self {
        self.sqlstate = Some(sqlstate.into());
        self
    }

    pub fn with_position(mut self, position: u32) -> Self {
        self.position = Some(position);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_and_cancel_are_distinct_codes() {
        // Both arrive as SQLSTATE 57014. The recorded intent picks the variant.
        assert_ne!(ErrorCode::TimedOut, ErrorCode::Cancelled);
        assert_eq!(ErrorCode::TimedOut.http_status(), 408);
        assert_eq!(ErrorCode::Cancelled.http_status(), 499);
    }

    #[test]
    fn errors_serialize_with_stable_codes() {
        let error = DomainError::new(ErrorCode::SyntaxError, "bad syntax")
            .with_sqlstate("42601")
            .with_position(12);
        let json = serde_json::to_value(&error).expect("serializable");

        assert_eq!(json["code"], "syntax_error");
        assert_eq!(json["sqlstate"], "42601");
        assert_eq!(json["position"], 12);
    }

    #[test]
    fn absent_optional_fields_are_omitted() {
        let json = serde_json::to_value(DomainError::internal("boom")).expect("serializable");
        assert!(json.get("sqlstate").is_none());
        assert!(json.get("position").is_none());
    }
}
