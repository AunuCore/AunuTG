use std::fmt;

/// Error returned by the Telegram Bot API (`ok: false` responses).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    /// Telegram error code, usually mirroring the HTTP status.
    pub error_code: i64,
    /// Human-readable description from Telegram.
    pub description: String,
    /// Flood-control wait in seconds (present on 429 responses).
    pub retry_after: Option<u64>,
    /// New chat id when a group migrated to a supergroup.
    pub migrate_to_chat_id: Option<i64>,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Telegram API error {}: {}",
            self.error_code, self.description
        )?;
        if let Some(seconds) = self.retry_after {
            write!(f, " (retry after {seconds}s)")?;
        }
        Ok(())
    }
}

impl std::error::Error for ApiError {}

/// Errors produced by `AunuTG`.
#[derive(Debug)]
pub enum Error {
    /// The Bot API returned `ok: false`.
    Api(ApiError),
    /// Transport-level HTTP failure.
    Http(reqwest::Error),
    /// A response or request payload failed to (de)serialize.
    Json(serde_json::Error),
    /// Local I/O failure (for example reading an upload file).
    Io(std::io::Error),
    /// No bot token was provided where one was required.
    MissingToken,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(error) => write!(f, "{error}"),
            Error::Http(error) => write!(f, "HTTP error: {error}"),
            Error::Json(error) => write!(f, "JSON error: {error}"),
            Error::Io(error) => write!(f, "I/O error: {error}"),
            Error::MissingToken => write!(
                f,
                "missing bot token (set TELEGRAM_BOT_TOKEN or AUNUTG_TOKEN)"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Api(error) => Some(error),
            Error::Http(error) => Some(error),
            Error::Json(error) => Some(error),
            Error::Io(error) => Some(error),
            Error::MissingToken => None,
        }
    }
}

impl From<ApiError> for Error {
    fn from(error: ApiError) -> Self {
        Error::Api(error)
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Error::Http(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Error::Json(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Io(error)
    }
}

/// Convenience result alias for `AunuTG` operations.
pub type Result<T> = std::result::Result<T, Error>;
