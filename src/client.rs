use crate::error::{ApiError, Error, Result};
use crate::types::InputFile;
use reqwest::multipart::{Form, Part};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

/// Flood-control retry behavior for API calls.
#[derive(Debug, Clone, Copy)]
pub struct RetryConfig {
    /// Maximum number of retries after a 429 response. Default 3.
    pub max_retries: u32,
    /// Cap for a single flood-control wait, in seconds. Default 60.
    pub max_wait_secs: u64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            max_wait_secs: 60,
        }
    }
}

#[derive(Debug, Deserialize)]
struct ResponseParameters {
    #[serde(default)]
    retry_after: Option<u64>,
    #[serde(default)]
    migrate_to_chat_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct ApiResponse<T> {
    ok: bool,
    #[serde(default)]
    result: Option<T>,
    #[serde(default)]
    error_code: Option<i64>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    parameters: Option<ResponseParameters>,
}

/// Async Telegram Bot API client.
///
/// ```no_run
/// # async fn run() -> aunutg::Result<()> {
/// let bot = aunutg::Bot::from_env()?;
/// let me = bot.get_me().await?;
/// println!("Logged in as @{}", me.username.as_deref().unwrap_or("?"));
/// bot.send_message(123456789, "Hello from AunuTG").send().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
#[must_use]
pub struct Bot {
    token: String,
    http: reqwest::Client,
    api_root: String,
    retry: RetryConfig,
}

impl fmt::Debug for Bot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bot")
            .field("token", &"<redacted>")
            .field("api_root", &self.api_root)
            .field("retry", &self.retry)
            .finish_non_exhaustive()
    }
}

impl Bot {
    /// Creates a client with the given bot token.
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            http: reqwest::Client::new(),
            api_root: "https://api.telegram.org".to_owned(),
            retry: RetryConfig::default(),
        }
    }

    /// Creates a client from `TELEGRAM_BOT_TOKEN` or `AUNUTG_TOKEN`.
    pub fn from_env() -> Result<Self> {
        let token = std::env::var("TELEGRAM_BOT_TOKEN")
            .or_else(|_| std::env::var("AUNUTG_TOKEN"))
            .map_err(|_| Error::MissingToken)?;
        if token.trim().is_empty() {
            return Err(Error::MissingToken);
        }
        Ok(Self::new(token))
    }

    /// Points the client at a local Bot API server.
    pub fn with_api_root(mut self, api_root: impl Into<String>) -> Self {
        api_root
            .into()
            .trim_end_matches('/')
            .clone_into(&mut self.api_root);
        self
    }

    /// Replaces the underlying HTTP client (proxies, custom TLS, timeouts).
    pub fn with_http_client(mut self, http: reqwest::Client) -> Self {
        self.http = http;
        self
    }

    /// Configures flood-control retries.
    pub fn with_retry(mut self, retry: RetryConfig) -> Self {
        self.retry = retry;
        self
    }

    fn method_url(&self, method: &str) -> String {
        format!("{}/bot{}/{}", self.api_root, self.token, method)
    }

    /// Raw Bot API call with JSON parameters — the escape hatch for methods
    /// without a typed builder yet.
    pub async fn call<T, P>(&self, method: &str, params: &P) -> Result<T>
    where
        T: DeserializeOwned,
        P: Serialize + ?Sized,
    {
        let mut attempt = 0;
        loop {
            let response = self
                .http
                .post(self.method_url(method))
                .json(params)
                .send()
                .await?;
            match self.parse_response::<T>(response).await {
                Ok(value) => return Ok(value),
                Err(Error::Api(api))
                    if api.retry_after.is_some() && attempt < self.retry.max_retries =>
                {
                    let wait = api.retry_after.unwrap_or(1).min(self.retry.max_wait_secs);
                    attempt += 1;
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Raw Bot API call with multipart form data (file uploads).
    pub async fn call_multipart<T>(&self, method: &str, form: Form) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // Multipart bodies cannot be replayed, so uploads are not retried.
        let response = self
            .http
            .post(self.method_url(method))
            .multipart(form)
            .send()
            .await?;
        self.parse_response(response).await
    }

    async fn parse_response<T: DeserializeOwned>(&self, response: reqwest::Response) -> Result<T> {
        let status = response.status();
        let body = response.bytes().await?;
        let parsed: ApiResponse<T> = serde_json::from_slice(&body).map_err(|error| {
            if status.is_success() {
                Error::Json(error)
            } else {
                Error::Api(ApiError {
                    error_code: i64::from(status.as_u16()),
                    description: String::from_utf8_lossy(&body).into_owned(),
                    retry_after: None,
                    migrate_to_chat_id: None,
                })
            }
        })?;
        if parsed.ok {
            parsed.result.ok_or_else(|| {
                Error::Api(ApiError {
                    error_code: 0,
                    description: "Telegram returned ok=true without a result".to_owned(),
                    retry_after: None,
                    migrate_to_chat_id: None,
                })
            })
        } else {
            Err(Error::Api(ApiError {
                error_code: parsed
                    .error_code
                    .unwrap_or_else(|| i64::from(status.as_u16())),
                description: parsed
                    .description
                    .unwrap_or_else(|| "unknown Telegram error".to_owned()),
                retry_after: parsed.parameters.as_ref().and_then(|p| p.retry_after),
                migrate_to_chat_id: parsed
                    .parameters
                    .as_ref()
                    .and_then(|p| p.migrate_to_chat_id),
            }))
        }
    }

    /// Builds the download URL for a `file_path` returned by `getFile`.
    pub fn file_url(&self, file_path: &str) -> String {
        format!("{}/file/bot{}/{}", self.api_root, self.token, file_path)
    }

    /// Downloads a file by its `file_path`.
    pub async fn download_file(&self, file_path: &str) -> Result<Vec<u8>> {
        let response = self
            .http
            .get(self.file_url(file_path))
            .send()
            .await?
            .error_for_status()?;
        Ok(response.bytes().await?.to_vec())
    }

    /// Downloads a file by `file_id` (calls `getFile` first).
    pub async fn download_file_by_id(&self, file_id: &str) -> Result<Vec<u8>> {
        let file = self.get_file(file_id.to_owned()).send().await?;
        match file.file_path {
            Some(path) => self.download_file(&path).await,
            None => Err(Error::Api(ApiError {
                error_code: 0,
                description: "Telegram returned a file without file_path".to_owned(),
                retry_after: None,
                migrate_to_chat_id: None,
            })),
        }
    }
}

/// Sends builder parameters as JSON, or as multipart form data when a file
/// upload or attachment is present.
pub(crate) async fn send_params<T, P>(
    bot: &Bot,
    method: &str,
    params: &P,
    files: Vec<(String, InputFile)>,
    attachments: Vec<(String, InputFile)>,
) -> Result<T>
where
    T: DeserializeOwned,
    P: Serialize,
{
    let needs_multipart = files.iter().any(|(_, file)| file.needs_upload())
        || attachments.iter().any(|(_, file)| file.needs_upload());
    if !needs_multipart {
        return bot.call(method, params).await;
    }
    let value = serde_json::to_value(params)?;
    let file_map: HashMap<&str, &InputFile> = files
        .iter()
        .map(|(name, file)| (name.as_str(), file))
        .collect();
    let mut form = Form::new();
    if let serde_json::Value::Object(map) = value {
        for (key, field_value) in map {
            if let Some(file) = file_map.get(key.as_str()) {
                let (next_form, text) = attach_file(form, key.clone(), file).await?;
                form = next_form.text(key, text);
            } else {
                let text = match &field_value {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Number(n) => n.to_string(),
                    other => serde_json::to_string(other)?,
                };
                form = form.text(key, text);
            }
        }
    }
    for (name, file) in &attachments {
        if file.needs_upload() {
            let (next_form, _) = attach_file(form, name.clone(), file).await?;
            form = next_form;
        }
    }
    bot.call_multipart(method, form).await
}

/// Attaches an [`InputFile`] to a multipart form under `field`, returning the
/// form and the JSON-side value (`attach://field` for uploads).
pub(crate) async fn attach_file(
    form: Form,
    field: String,
    file: &InputFile,
) -> Result<(Form, String)> {
    match file {
        InputFile::FileId(value) | InputFile::Url(value) => Ok((form, value.clone())),
        InputFile::Bytes { bytes, file_name } => {
            let part = Part::bytes(bytes.clone()).file_name(file_name.clone());
            Ok((form.part(field.clone(), part), format!("attach://{field}")))
        }
        InputFile::Path(path) => {
            let bytes = tokio::fs::read(path).await?;
            let file_name = path.file_name().map_or_else(
                || "file".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            );
            let part = Part::bytes(bytes).file_name(file_name);
            Ok((form.part(field.clone(), part), format!("attach://{field}")))
        }
    }
}
