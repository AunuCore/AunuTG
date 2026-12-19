use crate::error::{ApiError, Error, Result};
use crate::methods::{
    AnswerCallbackQuery, AnswerInlineQuery, BanChatMember, CopyMessage, DeleteMessage,
    EditMessageText, ForwardMessage, GetUpdates, PinChatMessage, SendAudio, SendChatAction,
    SendDice, SendDocument, SendMessage, SendPhoto, SendPoll, SendSticker, SendVideo, SendVoice,
    SetMessageReaction, SetWebhook, UnbanChatMember,
};
use crate::types::{
    BotCommand, BotCommandScope, BotFullInfo, BotSettings, ChatAction, ChatFullInfo, ChatId,
    ChatMember, File, InlineQueryResult, InputFile, InputPollOption, ReactionType, WebhookInfo,
};
use reqwest::multipart::{Form, Part};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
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
        let file = self.get_file(file_id).await?;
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

    // --- Direct methods -------------------------------------------------

    /// `getMe` — returns full information about the bot (Bot API 10.5).
    pub async fn get_me(&self) -> Result<BotFullInfo> {
        self.call("getMe", &serde_json::json!({})).await
    }

    /// `getFile` — basic information about a file, ready for download.
    pub async fn get_file(&self, file_id: &str) -> Result<File> {
        self.call("getFile", &serde_json::json!({ "file_id": file_id }))
            .await
    }

    /// `getWebhookInfo` — current webhook status.
    pub async fn get_webhook_info(&self) -> Result<WebhookInfo> {
        self.call("getWebhookInfo", &serde_json::json!({})).await
    }

    /// `deleteWebhook`.
    pub async fn delete_webhook(&self, drop_pending_updates: bool) -> Result<bool> {
        self.call(
            "deleteWebhook",
            &serde_json::json!({ "drop_pending_updates": drop_pending_updates }),
        )
        .await
    }

    /// `setMyCommands`.
    pub async fn set_my_commands(&self, commands: &[BotCommand]) -> Result<bool> {
        self.call(
            "setMyCommands",
            &serde_json::json!({ "commands": commands }),
        )
        .await
    }

    /// `setMyCommands` with an explicit scope and language.
    pub async fn set_my_commands_scoped(
        &self,
        commands: &[BotCommand],
        scope: Option<&BotCommandScope>,
        language_code: Option<&str>,
    ) -> Result<bool> {
        let mut params = serde_json::json!({ "commands": commands });
        if let Some(scope) = scope {
            params["scope"] = serde_json::to_value(scope)?;
        }
        if let Some(language) = language_code {
            params["language_code"] = serde_json::Value::String(language.to_owned());
        }
        self.call("setMyCommands", &params).await
    }

    /// `getMyCommands`.
    pub async fn get_my_commands(
        &self,
        scope: Option<&BotCommandScope>,
        language_code: Option<&str>,
    ) -> Result<Vec<BotCommand>> {
        let mut params = serde_json::json!({});
        if let Some(scope) = scope {
            params["scope"] = serde_json::to_value(scope)?;
        }
        if let Some(language) = language_code {
            params["language_code"] = serde_json::Value::String(language.to_owned());
        }
        self.call("getMyCommands", &params).await
    }

    /// `setMySettings` (Bot API 10.5) — change the bot's own settings.
    pub async fn set_my_settings(&self, settings: &BotSettings) -> Result<bool> {
        self.call("setMySettings", settings).await
    }

    /// `leaveChat`.
    pub async fn leave_chat(&self, chat_id: impl Into<ChatId>) -> Result<bool> {
        self.call(
            "leaveChat",
            &serde_json::json!({ "chat_id": chat_id.into() }),
        )
        .await
    }

    /// `getChat`.
    pub async fn get_chat(&self, chat_id: impl Into<ChatId>) -> Result<ChatFullInfo> {
        self.call("getChat", &serde_json::json!({ "chat_id": chat_id.into() }))
            .await
    }

    /// `getChatAdministrators`.
    pub async fn get_chat_administrators(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> Result<Vec<ChatMember>> {
        self.call(
            "getChatAdministrators",
            &serde_json::json!({ "chat_id": chat_id.into() }),
        )
        .await
    }

    /// `getChatMember`.
    pub async fn get_chat_member(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> Result<ChatMember> {
        self.call(
            "getChatMember",
            &serde_json::json!({ "chat_id": chat_id.into(), "user_id": user_id }),
        )
        .await
    }

    // --- Builder entry points -------------------------------------------

    pub fn send_message(
        &self,
        chat_id: impl Into<ChatId>,
        text: impl Into<String>,
    ) -> SendMessage<'_> {
        SendMessage::new(self, chat_id, text)
    }

    pub fn send_photo(&self, chat_id: impl Into<ChatId>, photo: InputFile) -> SendPhoto<'_> {
        SendPhoto::new(self, chat_id, photo)
    }

    pub fn send_document(
        &self,
        chat_id: impl Into<ChatId>,
        document: InputFile,
    ) -> SendDocument<'_> {
        SendDocument::new(self, chat_id, document)
    }

    pub fn send_video(&self, chat_id: impl Into<ChatId>, video: InputFile) -> SendVideo<'_> {
        SendVideo::new(self, chat_id, video)
    }

    pub fn send_audio(&self, chat_id: impl Into<ChatId>, audio: InputFile) -> SendAudio<'_> {
        SendAudio::new(self, chat_id, audio)
    }

    pub fn send_voice(&self, chat_id: impl Into<ChatId>, voice: InputFile) -> SendVoice<'_> {
        SendVoice::new(self, chat_id, voice)
    }

    pub fn send_sticker(&self, chat_id: impl Into<ChatId>, sticker: InputFile) -> SendSticker<'_> {
        SendSticker::new(self, chat_id, sticker)
    }

    pub fn send_chat_action(
        &self,
        chat_id: impl Into<ChatId>,
        action: ChatAction,
    ) -> SendChatAction<'_> {
        SendChatAction::new(self, chat_id, action)
    }

    pub fn edit_message_text(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        text: impl Into<String>,
    ) -> EditMessageText<'_> {
        EditMessageText::new(self, chat_id, message_id, text)
    }

    pub fn delete_message(&self, chat_id: impl Into<ChatId>, message_id: i64) -> DeleteMessage<'_> {
        DeleteMessage::new(self, chat_id, message_id)
    }

    pub fn answer_callback_query(
        &self,
        callback_query_id: impl Into<String>,
    ) -> AnswerCallbackQuery<'_> {
        AnswerCallbackQuery::new(self, callback_query_id)
    }

    pub fn forward_message(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> ForwardMessage<'_> {
        ForwardMessage::new(self, chat_id, from_chat_id, message_id)
    }

    pub fn copy_message(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> CopyMessage<'_> {
        CopyMessage::new(self, chat_id, from_chat_id, message_id)
    }

    pub fn pin_chat_message(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> PinChatMessage<'_> {
        PinChatMessage::new(self, chat_id, message_id)
    }

    pub fn ban_chat_member(&self, chat_id: impl Into<ChatId>, user_id: i64) -> BanChatMember<'_> {
        BanChatMember::new(self, chat_id, user_id)
    }

    pub fn unban_chat_member(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> UnbanChatMember<'_> {
        UnbanChatMember::new(self, chat_id, user_id)
    }

    pub fn get_updates(&self) -> GetUpdates<'_> {
        GetUpdates::new(self)
    }

    pub fn set_webhook(&self, url: impl Into<String>) -> SetWebhook<'_> {
        SetWebhook::new(self, url)
    }

    pub fn send_dice(&self, chat_id: impl Into<ChatId>) -> SendDice<'_> {
        SendDice::new(self, chat_id)
    }

    pub fn set_message_reaction(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        reaction: Vec<ReactionType>,
    ) -> SetMessageReaction<'_> {
        SetMessageReaction::new(self, chat_id, message_id, reaction)
    }

    pub fn answer_inline_query(
        &self,
        inline_query_id: impl Into<String>,
        results: Vec<InlineQueryResult>,
    ) -> AnswerInlineQuery<'_> {
        AnswerInlineQuery::new(self, inline_query_id, results)
    }

    pub fn send_poll(
        &self,
        chat_id: impl Into<ChatId>,
        question: impl Into<String>,
        options: Vec<InputPollOption>,
    ) -> SendPoll<'_> {
        SendPoll::new(self, chat_id, question, options)
    }
}

/// Attaches an [`InputFile`] to a multipart form under `field`, returning the
/// form and the JSON-side value (`attach://field` for uploads).
pub(crate) async fn attach_file(
    form: Form,
    field: &'static str,
    file: &InputFile,
) -> Result<(Form, String)> {
    match file {
        InputFile::FileId(value) | InputFile::Url(value) => Ok((form, value.clone())),
        InputFile::Bytes { bytes, file_name } => {
            let part = Part::bytes(bytes.clone()).file_name(file_name.clone());
            Ok((form.part(field, part), format!("attach://{field}")))
        }
        InputFile::Path(path) => {
            let bytes = tokio::fs::read(path).await?;
            let file_name = path.file_name().map_or_else(
                || "file".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            );
            let part = Part::bytes(bytes).file_name(file_name);
            Ok((form.part(field, part), format!("attach://{field}")))
        }
    }
}
