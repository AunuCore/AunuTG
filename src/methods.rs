//! Builder-style Bot API method calls.
//!
//! Every builder is created from [`Bot`](crate::Bot) (for example
//! `bot.send_message(chat_id, text)`) and executed with `.send().await`.

use crate::client::{attach_file, Bot};
use crate::error::Result;
use crate::types::{
    ChatAction, ChatId, InlineKeyboardMarkup, InlineQueryResult, InlineQueryResultsButton,
    InputFile, InputPollOption, LinkPreviewOptions, Message, MessageEntity, MessageId,
    MessageOrBool, ParseMode, ReactionType, ReplyMarkup, ReplyParameters, Update,
};
use reqwest::multipart::Form;
use serde::Serialize;

macro_rules! setter {
    ($name:ident, $field:ident, $type:ty) => {
        pub fn $name(mut self, value: $type) -> Self {
            self.params.$field = Some(value);
            self
        }
    };
}

/// `sendMessage` builder.
#[derive(Debug, Serialize)]
struct SendMessageParams {
    chat_id: ChatId,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct SendMessage<'a> {
    bot: &'a Bot,
    params: SendMessageParams,
}

impl<'a> SendMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, text: impl Into<String>) -> Self {
        Self {
            bot,
            params: SendMessageParams {
                chat_id: chat_id.into(),
                text: text.into(),
                message_thread_id: None,
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                disable_notification: None,
                protect_content: None,
                reply_parameters: None,
                reply_markup: None,
            },
        }
    }

    setter!(message_thread_id, message_thread_id, i64);
    setter!(parse_mode, parse_mode, ParseMode);
    setter!(entities, entities, Vec<MessageEntity>);
    setter!(
        link_preview_options,
        link_preview_options,
        LinkPreviewOptions
    );
    setter!(disable_notification, disable_notification, bool);
    setter!(protect_content, protect_content, bool);
    setter!(reply_markup, reply_markup, ReplyMarkup);

    /// Quote-replies to the given message.
    pub fn reply_to(mut self, message_id: i64) -> Self {
        self.params.reply_parameters = Some(ReplyParameters::new(message_id));
        self
    }

    pub fn reply_parameters(mut self, parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(parameters);
        self
    }

    pub async fn send(self) -> Result<Message> {
        self.bot.call("sendMessage", &self.params).await
    }
}

macro_rules! media_builder {
    ($name:ident, $method:literal, $field:ident) => {
        #[must_use = "builders do nothing until .send().await is called"]
        pub struct $name<'a> {
            bot: &'a Bot,
            chat_id: ChatId,
            file: InputFile,
            caption: Option<String>,
            parse_mode: Option<ParseMode>,
            disable_notification: Option<bool>,
            protect_content: Option<bool>,
            reply_parameters: Option<ReplyParameters>,
            reply_markup: Option<ReplyMarkup>,
            message_thread_id: Option<i64>,
        }

        impl<'a> $name<'a> {
            pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, file: InputFile) -> Self {
                Self {
                    bot,
                    chat_id: chat_id.into(),
                    file,
                    caption: None,
                    parse_mode: None,
                    disable_notification: None,
                    protect_content: None,
                    reply_parameters: None,
                    reply_markup: None,
                    message_thread_id: None,
                }
            }

            pub fn caption(mut self, caption: impl Into<String>) -> Self {
                self.caption = Some(caption.into());
                self
            }

            pub fn parse_mode(mut self, mode: ParseMode) -> Self {
                self.parse_mode = Some(mode);
                self
            }

            pub fn disable_notification(mut self, value: bool) -> Self {
                self.disable_notification = Some(value);
                self
            }

            pub fn protect_content(mut self, value: bool) -> Self {
                self.protect_content = Some(value);
                self
            }

            pub fn reply_to(mut self, message_id: i64) -> Self {
                self.reply_parameters = Some(ReplyParameters::new(message_id));
                self
            }

            pub fn reply_markup(mut self, markup: ReplyMarkup) -> Self {
                self.reply_markup = Some(markup);
                self
            }

            pub fn message_thread_id(mut self, thread_id: i64) -> Self {
                self.message_thread_id = Some(thread_id);
                self
            }

            pub async fn send(self) -> Result<Message> {
                if self.file.needs_upload() {
                    let mut form = Form::new().text("chat_id", self.chat_id.to_string());
                    let (form2, value) = attach_file(form, stringify!($field), &self.file).await?;
                    form = form2.text(stringify!($field), value);
                    if let Some(caption) = &self.caption {
                        form = form.text("caption", caption.clone());
                    }
                    if let Some(mode) = &self.parse_mode {
                        form = form.text(
                            "parse_mode",
                            serde_json::to_value(mode)?
                                .as_str()
                                .unwrap_or_default()
                                .to_owned(),
                        );
                    }
                    if let Some(value) = self.disable_notification {
                        form = form.text("disable_notification", value.to_string());
                    }
                    if let Some(value) = self.protect_content {
                        form = form.text("protect_content", value.to_string());
                    }
                    if let Some(thread_id) = self.message_thread_id {
                        form = form.text("message_thread_id", thread_id.to_string());
                    }
                    if let Some(parameters) = &self.reply_parameters {
                        form = form.text("reply_parameters", serde_json::to_string(parameters)?);
                    }
                    if let Some(markup) = &self.reply_markup {
                        form = form.text("reply_markup", serde_json::to_string(markup)?);
                    }
                    self.bot.call_multipart($method, form).await
                } else {
                    let params = MediaParams {
                        chat_id: self.chat_id.clone(),
                        file: self.file.clone(),
                        caption: self.caption.clone(),
                        parse_mode: self.parse_mode,
                        disable_notification: self.disable_notification,
                        protect_content: self.protect_content,
                        reply_parameters: self.reply_parameters.clone(),
                        reply_markup: self.reply_markup.clone(),
                        message_thread_id: self.message_thread_id,
                    };
                    // The file field name differs per method; serialize via a map.
                    let mut value = serde_json::to_value(&params)?;
                    if let serde_json::Value::Object(map) = &mut value {
                        let file_value = map.remove("file").unwrap_or(serde_json::Value::Null);
                        map.insert(stringify!($field).to_owned(), file_value);
                    }
                    self.bot.call($method, &value).await
                }
            }
        }
    };
}

#[derive(Debug, Serialize)]
struct MediaParams {
    chat_id: ChatId,
    file: InputFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
}

media_builder!(SendPhoto, "sendPhoto", photo);
media_builder!(SendDocument, "sendDocument", document);
media_builder!(SendVideo, "sendVideo", video);
media_builder!(SendAudio, "sendAudio", audio);
media_builder!(SendVoice, "sendVoice", voice);
media_builder!(SendSticker, "sendSticker", sticker);

/// `sendChatAction` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendChatAction<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    action: ChatAction,
    message_thread_id: Option<i64>,
}

impl<'a> SendChatAction<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, action: ChatAction) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            action,
            message_thread_id: None,
        }
    }

    pub fn message_thread_id(mut self, thread_id: i64) -> Self {
        self.message_thread_id = Some(thread_id);
        self
    }

    pub async fn send(self) -> Result<bool> {
        let mut params = serde_json::json!({ "chat_id": self.chat_id, "action": self.action });
        if let Some(thread_id) = self.message_thread_id {
            params["message_thread_id"] = serde_json::json!(thread_id);
        }
        self.bot.call("sendChatAction", &params).await
    }
}

/// `editMessageText` builder.
#[derive(Debug, Serialize)]
struct EditMessageTextParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageText<'a> {
    bot: &'a Bot,
    params: EditMessageTextParams,
}

impl<'a> EditMessageText<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        text: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: EditMessageTextParams {
                chat_id: Some(chat_id.into()),
                message_id: Some(message_id),
                inline_message_id: None,
                text: text.into(),
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                reply_markup: None,
            },
        }
    }

    /// Edits an inline message instead of a chat message.
    pub fn inline(
        bot: &'a Bot,
        inline_message_id: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: EditMessageTextParams {
                chat_id: None,
                message_id: None,
                inline_message_id: Some(inline_message_id.into()),
                text: text.into(),
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                reply_markup: None,
            },
        }
    }

    setter!(parse_mode, parse_mode, ParseMode);
    setter!(entities, entities, Vec<MessageEntity>);
    setter!(
        link_preview_options,
        link_preview_options,
        LinkPreviewOptions
    );
    setter!(reply_markup, reply_markup, InlineKeyboardMarkup);

    pub async fn send(self) -> Result<MessageOrBool> {
        self.bot.call("editMessageText", &self.params).await
    }
}

/// `deleteMessage` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteMessage<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    message_id: i64,
}

impl<'a> DeleteMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            message_id,
        }
    }

    pub async fn send(self) -> Result<bool> {
        self.bot
            .call(
                "deleteMessage",
                &serde_json::json!({ "chat_id": self.chat_id, "message_id": self.message_id }),
            )
            .await
    }
}

/// `answerCallbackQuery` builder.
#[derive(Debug, Serialize)]
struct AnswerCallbackQueryParams {
    callback_query_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_alert: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_time: Option<i64>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerCallbackQuery<'a> {
    bot: &'a Bot,
    params: AnswerCallbackQueryParams,
}

impl<'a> AnswerCallbackQuery<'a> {
    pub(crate) fn new(bot: &'a Bot, callback_query_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: AnswerCallbackQueryParams {
                callback_query_id: callback_query_id.into(),
                text: None,
                show_alert: None,
                url: None,
                cache_time: None,
            },
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    setter!(show_alert, show_alert, bool);
    setter!(cache_time, cache_time, i64);

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.params.url = Some(url.into());
        self
    }

    pub async fn send(self) -> Result<bool> {
        self.bot.call("answerCallbackQuery", &self.params).await
    }
}

/// `forwardMessage` builder.
#[derive(Debug, Serialize)]
struct ForwardMessageParams {
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    from_chat_id: ChatId,
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct ForwardMessage<'a> {
    bot: &'a Bot,
    params: ForwardMessageParams,
}

impl<'a> ForwardMessage<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: ForwardMessageParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                from_chat_id: from_chat_id.into(),
                message_id,
                disable_notification: None,
                protect_content: None,
            },
        }
    }

    setter!(message_thread_id, message_thread_id, i64);
    setter!(disable_notification, disable_notification, bool);
    setter!(protect_content, protect_content, bool);

    pub async fn send(self) -> Result<Message> {
        self.bot.call("forwardMessage", &self.params).await
    }
}

/// `copyMessage` builder.
#[derive(Debug, Serialize)]
struct CopyMessageParams {
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    from_chat_id: ChatId,
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct CopyMessage<'a> {
    bot: &'a Bot,
    params: CopyMessageParams,
}

impl<'a> CopyMessage<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: CopyMessageParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                from_chat_id: from_chat_id.into(),
                message_id,
                caption: None,
                parse_mode: None,
                disable_notification: None,
                protect_content: None,
                reply_parameters: None,
                reply_markup: None,
            },
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    setter!(parse_mode, parse_mode, ParseMode);
    setter!(disable_notification, disable_notification, bool);
    setter!(protect_content, protect_content, bool);
    setter!(reply_markup, reply_markup, ReplyMarkup);

    pub fn reply_to(mut self, message_id: i64) -> Self {
        self.params.reply_parameters = Some(ReplyParameters::new(message_id));
        self
    }

    pub async fn send(self) -> Result<MessageId> {
        self.bot.call("copyMessage", &self.params).await
    }
}

/// `pinChatMessage` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct PinChatMessage<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    message_id: i64,
    disable_notification: Option<bool>,
}

impl<'a> PinChatMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            message_id,
            disable_notification: None,
        }
    }

    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    pub async fn send(self) -> Result<bool> {
        let mut params =
            serde_json::json!({ "chat_id": self.chat_id, "message_id": self.message_id });
        if let Some(value) = self.disable_notification {
            params["disable_notification"] = serde_json::json!(value);
        }
        self.bot.call("pinChatMessage", &params).await
    }
}

/// `banChatMember` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct BanChatMember<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    user_id: i64,
    until_date: Option<i64>,
    revoke_messages: Option<bool>,
}

impl<'a> BanChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            user_id,
            until_date: None,
            revoke_messages: None,
        }
    }

    pub fn until_date(mut self, until_date: i64) -> Self {
        self.until_date = Some(until_date);
        self
    }

    pub fn revoke_messages(mut self, value: bool) -> Self {
        self.revoke_messages = Some(value);
        self
    }

    pub async fn send(self) -> Result<bool> {
        let mut params = serde_json::json!({ "chat_id": self.chat_id, "user_id": self.user_id });
        if let Some(until) = self.until_date {
            params["until_date"] = serde_json::json!(until);
        }
        if let Some(revoke) = self.revoke_messages {
            params["revoke_messages"] = serde_json::json!(revoke);
        }
        self.bot.call("banChatMember", &params).await
    }
}

/// `unbanChatMember` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnbanChatMember<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    user_id: i64,
    only_if_banned: Option<bool>,
}

impl<'a> UnbanChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            user_id,
            only_if_banned: None,
        }
    }

    pub fn only_if_banned(mut self, value: bool) -> Self {
        self.only_if_banned = Some(value);
        self
    }

    pub async fn send(self) -> Result<bool> {
        let mut params = serde_json::json!({ "chat_id": self.chat_id, "user_id": self.user_id });
        if let Some(value) = self.only_if_banned {
            params["only_if_banned"] = serde_json::json!(value);
        }
        self.bot.call("unbanChatMember", &params).await
    }
}

/// `getUpdates` builder.
#[derive(Debug, Serialize)]
struct GetUpdatesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allowed_updates: Option<Vec<String>>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUpdates<'a> {
    bot: &'a Bot,
    params: GetUpdatesParams,
}

impl<'a> GetUpdates<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetUpdatesParams {
                offset: None,
                limit: None,
                timeout: None,
                allowed_updates: None,
            },
        }
    }

    setter!(offset, offset, i64);
    setter!(limit, limit, i64);
    setter!(timeout, timeout, i64);
    setter!(allowed_updates, allowed_updates, Vec<String>);

    pub async fn send(self) -> Result<Vec<Update>> {
        self.bot.call("getUpdates", &self.params).await
    }
}

/// `setWebhook` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetWebhook<'a> {
    bot: &'a Bot,
    url: String,
    certificate: Option<InputFile>,
    ip_address: Option<String>,
    max_connections: Option<i64>,
    allowed_updates: Option<Vec<String>>,
    drop_pending_updates: Option<bool>,
    secret_token: Option<String>,
}

impl<'a> SetWebhook<'a> {
    pub(crate) fn new(bot: &'a Bot, url: impl Into<String>) -> Self {
        Self {
            bot,
            url: url.into(),
            certificate: None,
            ip_address: None,
            max_connections: None,
            allowed_updates: None,
            drop_pending_updates: None,
            secret_token: None,
        }
    }

    pub fn certificate(mut self, certificate: InputFile) -> Self {
        self.certificate = Some(certificate);
        self
    }

    pub fn ip_address(mut self, ip: impl Into<String>) -> Self {
        self.ip_address = Some(ip.into());
        self
    }

    pub fn max_connections(mut self, value: i64) -> Self {
        self.max_connections = Some(value);
        self
    }

    pub fn allowed_updates(mut self, updates: Vec<String>) -> Self {
        self.allowed_updates = Some(updates);
        self
    }

    pub fn drop_pending_updates(mut self, value: bool) -> Self {
        self.drop_pending_updates = Some(value);
        self
    }

    /// Secret token Telegram sends back in the `X-Telegram-Bot-Api-Secret-Token` header.
    pub fn secret_token(mut self, token: impl Into<String>) -> Self {
        self.secret_token = Some(token.into());
        self
    }

    pub async fn send(self) -> Result<bool> {
        if let Some(certificate) = &self.certificate {
            if certificate.needs_upload() {
                let mut form = Form::new().text("url", self.url.clone());
                let (form2, value) = attach_file(form, "certificate", certificate).await?;
                form = form2.text("certificate", value);
                if let Some(ip) = &self.ip_address {
                    form = form.text("ip_address", ip.clone());
                }
                if let Some(max) = self.max_connections {
                    form = form.text("max_connections", max.to_string());
                }
                if let Some(allowed) = &self.allowed_updates {
                    form = form.text("allowed_updates", serde_json::to_string(allowed)?);
                }
                if let Some(drop) = self.drop_pending_updates {
                    form = form.text("drop_pending_updates", drop.to_string());
                }
                if let Some(secret) = &self.secret_token {
                    form = form.text("secret_token", secret.clone());
                }
                return self.bot.call_multipart("setWebhook", form).await;
            }
        }
        let mut params = serde_json::json!({ "url": self.url });
        if let Some(ip) = &self.ip_address {
            params["ip_address"] = serde_json::json!(ip);
        }
        if let Some(max) = self.max_connections {
            params["max_connections"] = serde_json::json!(max);
        }
        if let Some(allowed) = &self.allowed_updates {
            params["allowed_updates"] = serde_json::json!(allowed);
        }
        if let Some(drop) = self.drop_pending_updates {
            params["drop_pending_updates"] = serde_json::json!(drop);
        }
        if let Some(secret) = &self.secret_token {
            params["secret_token"] = serde_json::json!(secret);
        }
        self.bot.call("setWebhook", &params).await
    }
}

/// `sendDice` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendDice<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    emoji: Option<String>,
    disable_notification: Option<bool>,
    protect_content: Option<bool>,
    reply_parameters: Option<ReplyParameters>,
}

impl<'a> SendDice<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            emoji: None,
            disable_notification: None,
            protect_content: None,
            reply_parameters: None,
        }
    }

    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.emoji = Some(emoji.into());
        self
    }

    pub fn reply_to(mut self, message_id: i64) -> Self {
        self.reply_parameters = Some(ReplyParameters::new(message_id));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let mut params = serde_json::json!({ "chat_id": self.chat_id });
        if let Some(emoji) = &self.emoji {
            params["emoji"] = serde_json::json!(emoji);
        }
        if let Some(value) = self.disable_notification {
            params["disable_notification"] = serde_json::json!(value);
        }
        if let Some(value) = self.protect_content {
            params["protect_content"] = serde_json::json!(value);
        }
        if let Some(parameters) = &self.reply_parameters {
            params["reply_parameters"] = serde_json::to_value(parameters)?;
        }
        self.bot.call("sendDice", &params).await
    }
}

/// `setMessageReaction` builder.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMessageReaction<'a> {
    bot: &'a Bot,
    chat_id: ChatId,
    message_id: i64,
    reaction: Vec<ReactionType>,
    is_big: Option<bool>,
}

impl<'a> SetMessageReaction<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        reaction: Vec<ReactionType>,
    ) -> Self {
        Self {
            bot,
            chat_id: chat_id.into(),
            message_id,
            reaction,
            is_big: None,
        }
    }

    pub fn is_big(mut self, value: bool) -> Self {
        self.is_big = Some(value);
        self
    }

    pub async fn send(self) -> Result<bool> {
        let mut params = serde_json::json!({
            "chat_id": self.chat_id,
            "message_id": self.message_id,
            "reaction": self.reaction,
        });
        if let Some(value) = self.is_big {
            params["is_big"] = serde_json::json!(value);
        }
        self.bot.call("setMessageReaction", &params).await
    }
}

/// `answerInlineQuery` builder.
#[derive(Debug, Serialize)]
struct AnswerInlineQueryParams {
    inline_query_id: String,
    results: Vec<InlineQueryResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_personal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    button: Option<InlineQueryResultsButton>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerInlineQuery<'a> {
    bot: &'a Bot,
    params: AnswerInlineQueryParams,
}

impl<'a> AnswerInlineQuery<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        inline_query_id: impl Into<String>,
        results: Vec<InlineQueryResult>,
    ) -> Self {
        Self {
            bot,
            params: AnswerInlineQueryParams {
                inline_query_id: inline_query_id.into(),
                results,
                cache_time: None,
                is_personal: None,
                next_offset: None,
                button: None,
            },
        }
    }

    setter!(cache_time, cache_time, i64);
    setter!(is_personal, is_personal, bool);
    setter!(button, button, InlineQueryResultsButton);

    pub fn next_offset(mut self, offset: impl Into<String>) -> Self {
        self.params.next_offset = Some(offset.into());
        self
    }

    pub async fn send(self) -> Result<bool> {
        self.bot.call("answerInlineQuery", &self.params).await
    }
}

/// `sendPoll` builder.
#[derive(Debug, Serialize)]
struct SendPollParams {
    chat_id: ChatId,
    question: String,
    options: Vec<InputPollOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_anonymous: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    type_: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allows_multiple_answers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    correct_option_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    open_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    close_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_closed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
}

#[must_use = "builders do nothing until .send().await is called"]
pub struct SendPoll<'a> {
    bot: &'a Bot,
    params: SendPollParams,
}

impl<'a> SendPoll<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        question: impl Into<String>,
        options: Vec<InputPollOption>,
    ) -> Self {
        Self {
            bot,
            params: SendPollParams {
                chat_id: chat_id.into(),
                question: question.into(),
                options,
                is_anonymous: None,
                type_: None,
                allows_multiple_answers: None,
                correct_option_id: None,
                explanation: None,
                open_period: None,
                close_date: None,
                is_closed: None,
                disable_notification: None,
                protect_content: None,
                reply_parameters: None,
            },
        }
    }

    setter!(is_anonymous, is_anonymous, bool);
    setter!(allows_multiple_answers, allows_multiple_answers, bool);
    setter!(correct_option_id, correct_option_id, i64);
    setter!(open_period, open_period, i64);
    setter!(close_date, close_date, i64);
    setter!(is_closed, is_closed, bool);
    setter!(disable_notification, disable_notification, bool);
    setter!(protect_content, protect_content, bool);

    /// Makes this a quiz poll with the given correct option index.
    pub fn quiz(mut self, correct_option_id: i64) -> Self {
        self.params.type_ = Some("quiz".to_owned());
        self.params.correct_option_id = Some(correct_option_id);
        self
    }

    pub fn explanation(mut self, explanation: impl Into<String>) -> Self {
        self.params.explanation = Some(explanation.into());
        self
    }

    pub fn reply_to(mut self, message_id: i64) -> Self {
        self.params.reply_parameters = Some(ReplyParameters::new(message_id));
        self
    }

    pub async fn send(self) -> Result<Message> {
        self.bot.call("sendPoll", &self.params).await
    }
}
